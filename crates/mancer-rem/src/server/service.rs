use crate::server::{handle::Connection, Event, EventEmitter};
use mancer_common::{
    pb,
    pb::{
        client::Nyx, rem_server::Rem, Action, Broadcast, DisconnectedResponse, HoldingResponse,
        NewPlayerResponse, SessionsResponse,
    },
    player, TokioStream,
};
use tokio::sync::{mpsc, OnceCell};
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};

type Result<T> = std::result::Result<Response<T>, Status>;
type Session = TokioStream<Broadcast>;

pub struct Service {
    connections: mpsc::Sender<Connection>,
    event_emitter: EventEmitter,
    nyx: OnceCell<Nyx>,
}

impl Service {
    pub(crate) const fn new(
        connections: mpsc::Sender<Connection>,
        event_emitter: EventEmitter,
    ) -> Self {
        Self {
            connections,
            event_emitter,
            nyx: OnceCell::const_new(),
        }
    }

    async fn nyx(&self) -> std::result::Result<Nyx, Box<Status>> {
        let nyx = self
            .nyx
            .get_or_try_init(|| async {
                let url = mancer_common::env::get("NYX_GRPC_URL", "http://nyx:50051");
                Nyx::connect(&url)
                    .await
                    .map_err(|err| Status::unavailable(err.to_string()))
            })
            .await?;
        Ok(nyx.clone())
    }

    async fn resync_sessions(&self) -> std::result::Result<(), Box<Status>> {
        let mut nyx = self.nyx().await?;
        nyx.resync_sessions()
            .await
            .map_err(|err| Status::unavailable(err.to_string()))?;
        drop(nyx);
        Ok(())
    }
}

#[tonic::async_trait]
impl Rem for Service {
    type SessionStream = Session;

    async fn session(
        &self,
        request: Request<tonic::Streaming<Action>>,
    ) -> Result<Self::SessionStream> {
        tracing::debug!("Server received connect request");
        if let Err(err) = self.resync_sessions().await {
            tracing::error!("resync sessions: {err}");
            return Err(*err);
        }
        let (outbound, inbound) = mpsc::channel(128);
        self.connections
            .send(Connection {
                inbound: request.into_inner(),
                outbound,
            })
            .await
            .map_err(|_| Status::unavailable("session closed"))?;
        Ok(Response::new(
            Box::pin(ReceiverStream::new(inbound)) as Self::SessionStream
        ))
    }

    async fn new_player(
        &self,
        request: Request<pb::NewPlayerRequest>,
    ) -> Result<NewPlayerResponse> {
        let player_id = player::Id::try_from(request.into_inner().player_id.as_str())
            .map_err(|err| Status::invalid_argument(err.to_string()))?;
        self.event_emitter
            .emit(Event::NewPlayer(player_id))
            .await
            .map_err(|_| Status::unavailable("bridge closed"))?;
        Ok(Response::new(NewPlayerResponse {
            player_id: player_id.to_string(),
        }))
    }

    async fn disconnected(
        &self,
        request: Request<pb::DisconnectedRequest>,
    ) -> Result<DisconnectedResponse> {
        let request = request.into_inner();
        let player_id = mancer_common::player::Id::try_from(request.player_id.as_str())
            .map_err(|err| Status::invalid_argument(err.to_string()))?;
        let reason = mancer_common::player::DisconnectReason::try_from(request.reason)
            .map_err(|err| Status::invalid_argument(err.to_string()))?;
        self.event_emitter
            .emit(Event::Disconnected { player_id, reason })
            .await
            .map_err(|_| Status::unavailable("bridge closed"))?;
        Ok(Response::new(DisconnectedResponse {
            player_id: player_id.to_string(),
        }))
    }

    async fn holding(&self, _request: Request<pb::HoldingRequest>) -> Result<HoldingResponse> {
        self.event_emitter
            .emit(Event::Holding)
            .await
            .map_err(|_| Status::unavailable("bridge closed"))?;
        Ok(Response::new(HoldingResponse {}))
    }

    async fn sessions(&self, request: Request<pb::SessionsRequest>) -> Result<SessionsResponse> {
        let request = request.into_inner();
        let mut player_ids = Vec::with_capacity(request.player_ids.len());
        for player_id in request.player_ids {
            let player_id = mancer_common::player::Id::try_from(player_id.as_str())
                .map_err(|err| Status::invalid_argument(err.to_string()))?;
            player_ids.push(player_id);
        }
        self.event_emitter
            .emit(Event::Sessions(player_ids))
            .await
            .map_err(|_| Status::unavailable("bridge closed"))?;
        Ok(Response::new(SessionsResponse {}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn new_player_lands_on_the_bridge_channel() {
        let (event_emitter, mut received) = Event::pair();
        let (connections, _connections) = mpsc::channel(1);
        let service = Service::new(connections, event_emitter);
        let player_id = mancer_common::player::Id::from(uuid::Uuid::now_v7());
        let response = Rem::new_player(
            &service,
            Request::new(pb::NewPlayerRequest {
                player_id: player_id.to_string(),
            }),
        )
        .await;
        drop(service);
        let accepted = match response {
            Ok(response) => response.into_inner(),
            Err(err) => panic!("new player was not accepted: {err}"),
        };
        assert_eq!(accepted.player_id, player_id.to_string());
        let event = received.recv().await;
        assert!(
            matches!(event, Some(Event::NewPlayer(id)) if id == player_id),
            "new player did not land on the bridge channel"
        );
    }

    #[tokio::test]
    async fn new_player_rejects_an_invalid_id() {
        let (event_emitter, _received) = Event::pair();
        let (connections, _connections) = mpsc::channel(1);
        let service = Service::new(connections, event_emitter);
        let response = Rem::new_player(
            &service,
            Request::new(pb::NewPlayerRequest {
                player_id: "not-a-player".to_string(),
            }),
        )
        .await;
        drop(service);
        assert!(
            matches!(response, Err(status) if status.code() == tonic::Code::InvalidArgument),
            "invalid player id was accepted"
        );
    }

    #[tokio::test]
    async fn disconnected_lands_on_the_bridge_channel() {
        let (event_emitter, mut received) = Event::pair();
        let (connections, _connections) = mpsc::channel(1);
        let service = Service::new(connections, event_emitter);
        let player_id = mancer_common::player::Id::from(uuid::Uuid::now_v7());
        let response = Rem::disconnected(
            &service,
            Request::new(pb::DisconnectedRequest {
                player_id: player_id.to_string(),
                reason: mancer_common::player::DisconnectReason::Quit.into(),
            }),
        )
        .await;
        drop(service);
        let departed = match response {
            Ok(response) => response.into_inner(),
            Err(err) => panic!("disconnect was not accepted: {err}"),
        };
        assert_eq!(departed.player_id, player_id.to_string());
        let event = received.recv().await;
        assert!(
            matches!(
                event,
                Some(Event::Disconnected { player_id: id, reason })
                    if id == player_id && reason == mancer_common::player::DisconnectReason::Quit
            ),
            "disconnect did not land on the bridge channel: {event:?}"
        );
    }

    #[tokio::test]
    async fn sessions_lands_on_the_bridge_channel() {
        let (event_emitter, mut received) = Event::pair();
        let (connections, _connections) = mpsc::channel(1);
        let service = Service::new(connections, event_emitter);
        let player_id = mancer_common::player::Id::from(uuid::Uuid::now_v7());
        let response = Rem::sessions(
            &service,
            Request::new(pb::SessionsRequest {
                player_ids: vec![player_id.to_string()],
            }),
        )
        .await;
        drop(service);
        assert!(response.is_ok(), "sessions was not accepted");
        let event = received.recv().await;
        assert!(
            matches!(event, Some(Event::Sessions(ref ids)) if ids.as_slice() == [player_id]),
            "sessions did not land on the bridge channel: {event:?}"
        );
    }

    #[tokio::test]
    async fn sessions_rejects_an_invalid_id() {
        let (event_emitter, _received) = Event::pair();
        let (connections, _connections) = mpsc::channel(1);
        let service = Service::new(connections, event_emitter);
        let response = Rem::sessions(
            &service,
            Request::new(pb::SessionsRequest {
                player_ids: vec!["not-a-player".to_string()],
            }),
        )
        .await;
        drop(service);
        assert!(
            matches!(response, Err(status) if status.code() == tonic::Code::InvalidArgument),
            "invalid player id was accepted"
        );
    }

    #[tokio::test]
    async fn holding_lands_on_the_bridge_channel() {
        let (event_emitter, mut received) = Event::pair();
        let (connections, _connections) = mpsc::channel(1);
        let service = Service::new(connections, event_emitter);
        let response = Rem::holding(&service, Request::new(pb::HoldingRequest {})).await;
        drop(service);
        assert!(response.is_ok(), "holding was not accepted");
        let event = received.recv().await;
        assert!(
            matches!(event, Some(Event::Holding)),
            "holding did not land on the bridge channel: {event:?}"
        );
    }
}
