use crate::{
    pb::{
        nyx_client::NyxClient, rem_client::RemClient, Action, Broadcast, DisconnectedRequest,
        DisconnectedResponse, HoldRequest, HoldResponse, HoldingRequest, HoldingResponse,
        NewPlayerRequest, NewPlayerResponse, ResyncSessionsRequest, ResyncSessionsResponse,
        SessionsRequest, SessionsResponse,
    },
    player::{DisconnectReason, Id},
};
use std::time::Duration;
use tokio_stream::Stream;
use tonic::{
    transport::{Channel, Endpoint},
    Request, Status, Streaming,
};

/// Client for the Rem gRPC server.
#[derive(Debug, Clone)]
pub struct Client {
    client: RemClient<Channel>,
}

impl Client {
    /// Create a new client connected to the specified address.
    ///
    /// # Errors
    ///
    /// Returns a transport error if the connection cannot be established.
    pub async fn connect(addr: &str) -> Result<Self, tonic::transport::Error> {
        let client = RemClient::new(channel(addr).await?);
        Ok(Self { client })
    }

    /// Create a new client with an existing channel.
    #[must_use]
    pub fn new(channel: Channel) -> Self {
        let client = RemClient::new(channel);
        Self { client }
    }

    /// Open the player stream.
    ///
    /// Nyx sends actions. Rem sends broadcasts. The call lasts until either
    /// side drops it.
    ///
    /// # Errors
    ///
    /// Returns a gRPC status error if the RPC call fails.
    pub async fn connect_players<S>(
        &mut self,
        outbound: S,
    ) -> Result<Streaming<Broadcast>, Box<Status>>
    where
        S: Stream<Item = Action> + Send + 'static,
    {
        let response = self.client.session(Request::new(outbound)).await?;
        Ok(response.into_inner())
    }

    /// Send a login to Rem.
    ///
    /// The call returns when the login is queued for the bridge. Rem's bridge
    /// then accepts the player.
    ///
    /// # Errors
    ///
    /// Returns a gRPC status error if the player id is rejected or the bridge
    /// is gone.
    pub async fn new_player(&mut self, player_id: Id) -> Result<NewPlayerResponse, Box<Status>> {
        let response = self
            .client
            .new_player(Request::new(NewPlayerRequest {
                player_id: player_id.to_string(),
            }))
            .await?;
        Ok(response.into_inner())
    }

    /// Tell Rem a player has disconnected.
    ///
    /// The call returns when the depart is queued for the bridge. A failure
    /// before that return leaves the depart unsent.
    ///
    /// # Errors
    ///
    /// Returns a gRPC status error if the player id or reason is rejected or
    /// the bridge is gone.
    pub async fn disconnected(
        &mut self,
        player_id: Id,
        reason: DisconnectReason,
    ) -> Result<DisconnectedResponse, Box<Status>> {
        let response = self
            .client
            .disconnected(Request::new(DisconnectedRequest {
                player_id: player_id.to_string(),
                reason: reason.into(),
            }))
            .await?;
        Ok(response.into_inner())
    }

    /// Tell Rem that Nyx is holding player input.
    ///
    /// The call returns when the notice is queued for Rem's bridge.
    ///
    /// # Errors
    ///
    /// Returns a gRPC status error if the bridge is gone.
    pub async fn holding(&mut self) -> Result<HoldingResponse, Box<Status>> {
        let response = self.client.holding(Request::new(HoldingRequest {})).await?;
        Ok(response.into_inner())
    }

    /// Send Nyx's active sessions to Rem.
    ///
    /// The call returns when the set is queued for the bridge. Rem installs
    /// those players with no welcome.
    ///
    /// # Errors
    ///
    /// Returns a gRPC status error if a player id is rejected or the bridge
    /// is gone.
    pub async fn sessions(&mut self, player_ids: &[Id]) -> Result<SessionsResponse, Box<Status>> {
        let response = self
            .client
            .sessions(Request::new(SessionsRequest {
                player_ids: player_ids.iter().map(ToString::to_string).collect(),
            }))
            .await?;
        Ok(response.into_inner())
    }
}

/// Client for the Nyx gRPC server.
#[derive(Debug, Clone)]
pub struct Nyx {
    client: NyxClient<Channel>,
}

impl Nyx {
    /// Create a new client connected to the specified address.
    ///
    /// # Errors
    ///
    /// Returns a transport error if the connection cannot be established.
    pub async fn connect(addr: &str) -> Result<Self, tonic::transport::Error> {
        let client = NyxClient::new(channel(addr).await?);
        Ok(Self { client })
    }

    /// Ask Nyx to queue player input.
    ///
    /// The call returns when the request is queued. Nyx calls `Holding` once
    /// its bridge has the hold.
    ///
    /// # Errors
    ///
    /// Returns a gRPC status error if the bridge is gone.
    pub async fn hold(&mut self) -> Result<HoldResponse, Box<Status>> {
        let response = self.client.hold(Request::new(HoldRequest {})).await?;
        Ok(response.into_inner())
    }

    /// Ask Nyx to send its active sessions.
    ///
    /// The call returns when the request is queued. Nyx then calls `Sessions`.
    ///
    /// # Errors
    ///
    /// Returns a gRPC status error if the bridge is gone.
    pub async fn resync_sessions(&mut self) -> Result<ResyncSessionsResponse, Box<Status>> {
        let response = self
            .client
            .resync_sessions(Request::new(ResyncSessionsRequest {}))
            .await?;
        Ok(response.into_inner())
    }
}

async fn channel(addr: &str) -> Result<Channel, tonic::transport::Error> {
    let endpoint = Endpoint::from_shared(addr.to_string())?
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(10))
        .tcp_keepalive(Some(Duration::from_secs(30)));
    endpoint.connect().await
}
