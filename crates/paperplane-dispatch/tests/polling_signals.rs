#[cfg(any(unix, windows))]
mod native {
    use std::io::Write;
    #[cfg(unix)]
    use std::io::{BufRead, BufReader};
    use std::process::Command;
    #[cfg(unix)]
    use std::process::{Child, Stdio};
    #[cfg(unix)]
    use std::sync::mpsc;
    #[cfg(unix)]
    use std::time::{Duration, Instant};

    use paperplane_client::{Bot, HttpRequest, Transport, TransportFuture};
    use paperplane_dispatch::{Concurrency, Dispatcher, Polling, Router, UpdateExecutor};
    use paperplane_test::{MockResponse, MockTransport};

    #[derive(Debug)]
    struct SignalTransport(MockTransport);

    impl Transport for SignalTransport {
        fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
            Box::pin(async move {
                if request.method == "getUpdates" {
                    std::io::stdout().write_all(b"signal-ready\n").unwrap();
                    std::io::stdout().flush().unwrap();
                    std::future::pending().await
                } else {
                    self.0.send(request).await
                }
            })
        }
    }

    #[cfg(unix)]
    struct ChildProcess(Child);

    #[cfg(unix)]
    impl Drop for ChildProcess {
        fn drop(&mut self) {
            if self.0.try_wait().unwrap().is_none() {
                self.0.kill().unwrap();
                self.0.wait().unwrap();
            }
        }
    }

    #[test]
    fn os_signals_stop_polling_in_a_separate_process() {
        if std::env::var_os("PAPERPLANE_SIGNAL_CHILD").is_some() {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                let dispatcher = matches!(
                    std::env::var("PAPERPLANE_SIGNAL_DISPATCHER").as_deref(),
                    Ok("1")
                );
                let mut responses = Vec::new();
                if dispatcher {
                    let me = serde_json::from_value(
                        serde_json::json!({"id":42,"is_bot":true,"first_name":"signal"}),
                    )
                    .unwrap();
                    responses.push(MockResponse::ok::<paperplane_client::GetMe>(&me).unwrap());
                }
                responses
                    .push(MockResponse::ok::<paperplane_client::DeleteWebhook>(&true).unwrap());
                let transport = SignalTransport(MockTransport::new(responses));
                let bot =
                    Bot::with_transport("42:signal-secret".parse().unwrap(), transport).build();
                let router = Router::new();
                if dispatcher {
                    Dispatcher::new(router).run_polling(bot).await.unwrap();
                } else {
                    let executor =
                        UpdateExecutor::new(router.clone(), Concurrency::default()).unwrap();
                    Polling::new(bot, &router).run(&executor).await.unwrap();
                }
            });
            return;
        }
        #[cfg(windows)]
        assert!(
            Command::new("python")
                .arg(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("tests/support/polling_ctrl_c.py")
                )
                .arg(std::env::current_exe().unwrap())
                .status()
                .unwrap()
                .success()
        );
        #[cfg(unix)]
        for (signal, dispatcher) in [
            ("-INT", false),
            ("-TERM", false),
            ("-INT", true),
            ("-TERM", true),
        ] {
            let mut process = ChildProcess(
                Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "native::os_signals_stop_polling_in_a_separate_process",
                        "--nocapture",
                    ])
                    .env("PAPERPLANE_SIGNAL_CHILD", "1")
                    .env(
                        "PAPERPLANE_SIGNAL_DISPATCHER",
                        if dispatcher { "1" } else { "0" },
                    )
                    .stdout(Stdio::piped())
                    .stderr(Stdio::inherit())
                    .spawn()
                    .unwrap(),
            );
            let stdout = process.0.stdout.take().unwrap();
            let (ready, received) = mpsc::channel();
            let reader = std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    if line.unwrap() == "signal-ready" {
                        ready.send(()).unwrap();
                    }
                }
            });
            received.recv_timeout(Duration::from_secs(20)).unwrap();
            assert!(
                Command::new("kill")
                    .args([signal, &process.0.id().to_string()])
                    .status()
                    .unwrap()
                    .success()
            );
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if let Some(status) = process.0.try_wait().unwrap() {
                    assert!(status.success(), "child failed after {signal}: {status}");
                    break;
                }
                assert!(Instant::now() < deadline, "child ignored {signal}");
                std::thread::sleep(Duration::from_millis(10));
            }
            reader.join().unwrap();
        }
    }
}
