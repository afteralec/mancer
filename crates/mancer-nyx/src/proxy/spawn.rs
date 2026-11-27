use crate::proxy::error::Result;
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
        let future = async move { Err(std::io::Error::other("Test error").into()) };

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
