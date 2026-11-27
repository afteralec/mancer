use std::future::Future;
use tokio::task::JoinHandle;

pub fn spawn<F, E>(f: F) -> JoinHandle<()>
where
    F: Future<Output = Result<(), E>> + Send + 'static,
    E: std::fmt::Debug + Send + 'static,
{
    tokio::spawn(async move {
        if let Err(err) = f.await {
            tracing::error!("{err:#?}");
        }
    })
}
