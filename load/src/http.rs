use std::io;
use std::time::Duration;

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};

pub const SECRET_TOKEN: &str = "paperplane-load-secret";
pub(crate) const PROCESSING_TIME_HEADER: &str = "x-paperplane-processing-ns";

pub fn update_request(update_id: u64) -> Vec<u8> {
    let body = format!(
        concat!(
            r#"{{"update_id":{id},"message":{{"message_id":{id},"date":1700000000,"#,
            r#""chat":{{"id":{chat},"type":"private","first_name":"Load"}},"#,
            r#""from":{{"id":{chat},"is_bot":false,"first_name":"Load"}},"text":"ping {id}"}}}}"#
        ),
        id = update_id,
        chat = 1_000 + update_id % 1_000,
    );
    format!(
        "POST / HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nX-Telegram-Bot-Api-Secret-Token: {SECRET_TOKEN}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}

pub async fn read_response(reader: &mut (impl AsyncBufRead + Unpin)) -> io::Result<u16> {
    response(reader).await.map(|(status, _, _)| status)
}

pub async fn read_webhook_reply(
    reader: &mut (impl AsyncBufRead + Unpin),
    update_id: u64,
) -> io::Result<u16> {
    read_timed_webhook_reply(reader, update_id)
        .await
        .map(|(status, _)| status)
}

pub(crate) async fn read_timed_webhook_reply(
    reader: &mut (impl AsyncBufRead + Unpin),
    update_id: u64,
) -> io::Result<(u16, Option<Duration>)> {
    let (status, body, processing_time) = response(reader).await?;
    if status == 200 {
        let reply: serde_json::Value = serde_json::from_slice(&body)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if reply["method"] != "sendMessage"
            || reply["chat_id"] != 1_000 + update_id % 1_000
            || reply["text"] != format!("ping {update_id}")
        {
            return Err(invalid(
                "the webhook did not return the expected Telegram reply",
            ));
        }
    }
    Ok((status, processing_time))
}

async fn response(
    reader: &mut (impl AsyncBufRead + Unpin),
) -> io::Result<(u16, Vec<u8>, Option<Duration>)> {
    let mut line = String::new();
    if reader.read_line(&mut line).await? == 0 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let status = line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| invalid("malformed status line"))?;
    let mut length = 0;
    let mut processing_time = None;
    loop {
        line.clear();
        if reader.read_line(&mut line).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let header = line.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            break;
        }
        let Some((name, value)) = header.split_once(':') else {
            return Err(invalid("malformed header"));
        };
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err(invalid(
                "chunked responses are not expected from the webhook",
            ));
        }
        if name.eq_ignore_ascii_case("content-length") {
            length = value
                .trim()
                .parse()
                .map_err(|_| invalid("malformed content length"))?;
        }
        if name.eq_ignore_ascii_case(PROCESSING_TIME_HEADER) {
            let value = value.trim_matches([' ', '\t']);
            if processing_time.is_some()
                || value.is_empty()
                || !value.bytes().all(|byte| byte.is_ascii_digit())
            {
                return Err(invalid("malformed or duplicate server processing time"));
            }
            let nanoseconds = value
                .parse()
                .map_err(|_| invalid("server processing time exceeds u64 nanoseconds"))?;
            processing_time = Some(Duration::from_nanos(nanoseconds));
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).await?;
    Ok((status, body, processing_time))
}

#[cfg(test)]
mod tests {
    use paperplane_types::Update;

    use super::*;

    #[test]
    fn the_request_carries_a_valid_update_with_its_secret_and_length() {
        let request = String::from_utf8(update_request(42)).unwrap();
        let (head, body) = request.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("POST / HTTP/1.1\r\n"));
        assert!(head.contains(&format!("X-Telegram-Bot-Api-Secret-Token: {SECRET_TOKEN}")));
        assert!(head.contains(&format!("Content-Length: {}", body.len())));
        let update: Update = serde_json::from_str(body).unwrap();
        assert_eq!(update.update_id, 42);
    }

    #[tokio::test]
    async fn responses_are_read_through_their_body_so_the_connection_can_be_reused() {
        let stream = b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\n\r\n{}HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n";
        let mut reader = &stream[..];
        assert_eq!(read_response(&mut reader).await.unwrap(), 200);
        assert_eq!(read_response(&mut reader).await.unwrap(), 401);
        assert_eq!(
            read_response(&mut reader).await.unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }

    #[tokio::test]
    async fn processing_times_are_optional_and_keep_nanosecond_precision() {
        let body = r#"{"method":"sendMessage","chat_id":1042,"text":"ping 42"}"#;
        for nanoseconds in [0, 123_456, u64::MAX] {
            let stream = format!(
                "HTTP/1.1 200 OK\r\nX-Paperplane-Processing-Ns: {nanoseconds}\r\nContent-Length: {}\r\n\r\n{body}HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n",
                body.len()
            );
            let mut reader = stream.as_bytes();
            assert_eq!(
                read_timed_webhook_reply(&mut reader, 42).await.unwrap(),
                (200, Some(Duration::from_nanos(nanoseconds)))
            );
            assert_eq!(
                read_timed_webhook_reply(&mut reader, 42).await.unwrap(),
                (401, None)
            );
        }
    }

    #[tokio::test]
    async fn malformed_processing_times_are_rejected() {
        for value in [
            "",
            "+1",
            "-1",
            "later",
            "\u{00a0}1",
            "1\u{00a0}",
            "\u{000b}1",
            "1\u{000b}",
            "18446744073709551616",
            "1\r\nx-paperplane-processing-ns: 2",
        ] {
            let stream = format!(
                "HTTP/1.1 200 OK\r\nx-paperplane-processing-ns: {value}\r\nContent-Length: 0\r\n\r\n"
            );
            let mut reader = stream.as_bytes();
            assert_eq!(
                read_response(&mut reader).await.unwrap_err().kind(),
                io::ErrorKind::InvalidData,
                "{value:?}"
            );
        }
    }

    #[tokio::test]
    async fn malformed_or_chunked_responses_are_errors() {
        for stream in [
            &b"garbage\r\n\r\n"[..],
            b"HTTP/1.1 200 OK\r\nbroken header\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nContent-Length: ten\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\n{}",
        ] {
            let mut reader = stream;
            assert!(read_response(&mut reader).await.is_err());
        }
    }
}
