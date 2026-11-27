use super::Result;
use std::future::Future;
use tokio::task::JoinHandle;

pub fn spawn<F>(f: F) -> JoinHandle<()>
where
    F: Future<Output = Result<()>> + Send + 'static,
{
    tokio::spawn(async move {
        if let Err(err) = f.await {
            tracing::error!("{err:#?}");
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proxy::listener::Error;
    use std::time::Duration;
    use tokio::time::sleep;
    use tracing_test::traced_test;

    #[tokio::test]
    async fn test_spawn_successful_future() {
        let future = async move { Ok(()) };

        let handle = spawn(future);
        let result = handle.await;
        assert!(result.is_ok(), "Task should complete successfully");
    }

    #[tokio::test]
    #[traced_test]
    async fn test_spawn_error_future() {
        let future = async move { Err(Error::Io(std::io::Error::other("Test error"))) };

        let handle = spawn(future);
        let result = handle.await;
        assert!(
            result.is_ok(),
            "Task should complete (error should be caught internally)"
        );

        assert!(logs_contain("Test error") || logs_contain("Io"));
    }

    #[tokio::test]
    async fn test_spawn_returns_join_handle() {
        let future = async { Ok(()) };
        let handle = spawn(future);

        let result = handle.await;
        assert!(result.is_ok(), "JoinHandle should resolve successfully");
    }

    #[tokio::test]
    async fn test_concurrent_spawns() {
        let handle1 = spawn(async move {
            sleep(Duration::from_millis(10)).await;
            Ok(())
        });

        let handle2 = spawn(async move {
            sleep(Duration::from_millis(20)).await;
            Ok(())
        });

        let handle3 = spawn(async move {
            sleep(Duration::from_millis(5)).await;
            Ok(())
        });

        let (result1, result2, result3) = tokio::join!(handle1, handle2, handle3);

        assert!(result1.is_ok());
        assert!(result2.is_ok());
        assert!(result3.is_ok());
    }

    #[tokio::test]
    async fn test_spawn_with_different_error_types() {
        use crate::proxy::listener::{Command, CommandError, Event, EventError, Protocol};
        use std::net::SocketAddr;
        use tokio::sync::mpsc;

        let (tx, rx) = mpsc::channel::<Command>(1);
        drop(rx);
        let Err(send_error) = tx.send(Command::Stop).await else {
            panic!("Expected send to fail")
        };
        let handle1 = spawn(async move { Err(Error::Command(CommandError::Send(send_error))) });

        let (tx2, rx2) = mpsc::channel::<Event>(1);
        drop(rx2);
        let event = Event::Shutdown {
            protocol: Protocol::WebSocket,
            addr: "127.0.0.1:8080"
                .parse::<SocketAddr>()
                .unwrap_or_else(|_| panic!("Valid address")),
        };
        let Err(send_error2) = tx2.send(event).await else {
            panic!("Expected send to fail")
        };
        let handle2 = spawn(async move { Err(Error::Event(EventError::Send(send_error2))) });

        let handle3 = spawn(async {
            Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Permission denied",
            )))
        });

        let (result1, result2, result3) = tokio::join!(handle1, handle2, handle3);

        assert!(result1.is_ok());
        assert!(result2.is_ok());
        assert!(result3.is_ok());
    }

    #[tokio::test]
    async fn test_spawn_task_cancellation() {
        let handle = spawn(async move {
            sleep(Duration::from_secs(10)).await;
            Ok(())
        });

        sleep(Duration::from_millis(10)).await;
        handle.abort();

        let result = handle.await;
        assert!(result.is_err(), "Cancelled task should return an error");
        if let Err(e) = result {
            assert!(e.is_cancelled(), "Error should indicate cancellation");
        }
    }
}
