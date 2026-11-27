use std::time::Duration;
use tokio::time::sleep;

pub enum Retry<T = ()> {
    Idle,
    Again(T),
}

impl Retry {
    /// Pause between dials that were refused.
    const DELAY: Duration = Duration::from_millis(200);

    pub async fn wait() {
        sleep(Self::DELAY).await;
    }
}
