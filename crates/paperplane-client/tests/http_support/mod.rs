pub(super) fn error_chain(error: &(dyn std::error::Error + 'static)) -> String {
    let mut chain = error.to_string();
    let mut next = error.source();
    while let Some(source) = next {
        chain.push_str(&source.to_string());
        next = source.source();
    }
    chain
}

#[cfg(feature = "reqwest")]
pub(super) async fn read_headers(connection: &mut tokio::net::TcpStream) -> String {
    use tokio::io::AsyncReadExt;

    let mut headers = Vec::new();
    while !headers.ends_with(b"\r\n\r\n") {
        headers.push(connection.read_u8().await.unwrap());
    }
    String::from_utf8(headers).unwrap()
}
