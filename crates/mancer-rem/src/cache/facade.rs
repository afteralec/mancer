use crate::cache::Result;
use redis::{aio::MultiplexedConnection, AsyncCommands};

#[derive(Clone, Debug)]
pub struct Cache {
    connection: MultiplexedConnection,
}

impl Cache {
    #[must_use]
    pub(crate) const fn new(connection: MultiplexedConnection) -> Self {
        Self { connection }
    }

    pub(crate) async fn get(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let mut connection = self.connection.clone();
        connection.get(key).await.map_err(Into::into)
    }

    pub(crate) async fn set(&self, key: &str, value: &[u8]) -> Result<()> {
        let mut connection = self.connection.clone();
        connection.set(key, value).await.map_err(Into::into)
    }
}
