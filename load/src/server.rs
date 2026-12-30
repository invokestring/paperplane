use std::io;
use std::net::SocketAddr;
use std::process::Stdio;
use std::time::Instant;

use axum::body::Body;
use axum::http::{HeaderValue, Request};
use axum::middleware::{self, Next};
use axum::response::Response;
use paperplane_client::{Bot, HttpRequest, Token, Transport, TransportError, TransportFuture};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Ctx, Dispatcher, HandlerResult, Router, WebhookError, WebhookHandler, WebhookReply,
};
use paperplane_types::Message;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::{Child, Command};

use crate::http::{PROCESSING_TIME_HEADER, SECRET_TOKEN};

const TOKEN: &str = "4200000000:paperplane-load-token";
pub const LISTENING: &str = "listening on ";

#[derive(Debug, thiserror::Error)]
#[error("the load test server makes no requests to Telegram, but a handler sent {method}")]
struct NoTelegram {
    method: &'static str,
}

#[derive(Debug)]
struct OfflineTransport;

impl Transport for OfflineTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(std::future::ready(Err(TransportError::permanent(
            NoTelegram {
                method: request.method,
            },
        ))))
    }
}

async fn echo(message: Ctx<Message>, reply: WebhookReply) -> HandlerResult {
    let text = message.text.clone().unwrap_or_default();
    reply.send(message.answer(text)).await?;
    Ok(())
}

pub fn handler(dispatcher: &Dispatcher) -> Result<WebhookHandler, WebhookError> {
    let token: Token = TOKEN
        .parse()
        .expect("the constant load test token has the bot token format");
    let bot = Bot::with_transport(token, OfflineTransport).build();
    dispatcher
        .webhook(bot, "https://load.example/")
        .secret_token(SECRET_TOKEN)
        .prepare()
}

pub fn dispatcher() -> Dispatcher {
    Dispatcher::new(Router::new().message(any(), echo))
}

pub async fn serve(listener: TcpListener) -> io::Result<()> {
    serve_dispatcher(listener, dispatcher()).await
}

async fn record_processing_time(request: Request<Body>, next: Next) -> Response {
    let started = Instant::now();
    let mut response = next.run(request).await;
    let nanoseconds = started.elapsed().as_nanos().to_string();
    response.headers_mut().insert(
        PROCESSING_TIME_HEADER,
        HeaderValue::from_str(&nanoseconds)
            .expect("elapsed nanoseconds contain only valid HTTP header digits"),
    );
    response
}

pub async fn serve_dispatcher(listener: TcpListener, dispatcher: Dispatcher) -> io::Result<()> {
    let handler = handler(&dispatcher).map_err(io::Error::other)?;
    let app = axum::Router::new()
        .fallback_service(handler.into_router())
        .layer(middleware::from_fn(record_processing_time))
        .into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app).await
}

pub async fn spawn() -> Result<(Child, SocketAddr), Box<dyn std::error::Error>> {
    let mut child = Command::new(std::env::current_exe()?)
        .arg("serve")
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let stdout = child.stdout.take().ok_or("the server has no stdout")?;
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).await?;
    let address = line
        .trim()
        .strip_prefix(LISTENING)
        .ok_or_else(|| format!("unexpected server output: {line:?}"))?
        .parse()?;
    Ok((child, address))
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncWriteExt, BufReader};
    use tokio::net::TcpStream;

    use super::*;
    use crate::http::{read_response, update_request};

    #[tokio::test]
    async fn the_server_answers_each_update_with_a_reply_on_one_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(serve(listener));
        let (reader, mut writer) = TcpStream::connect(address).await.unwrap().into_split();
        let mut reader = BufReader::new(reader);
        for update_id in 1..=3 {
            writer.write_all(&update_request(update_id)).await.unwrap();
            assert_eq!(read_response(&mut reader).await.unwrap(), 200);
        }
    }
}
