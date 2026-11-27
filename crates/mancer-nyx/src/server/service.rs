use crate::server::{Event, EventEmitter};
use mancer_common::pb::{nyx_server::Nyx, HoldResponse, ResyncSessionsResponse};
use tonic::{Request, Response, Status};

type Result<T> = std::result::Result<Response<T>, Status>;

pub struct Service {
    event_emitter: EventEmitter,
}

impl Service {
    pub(crate) const fn new(event_emitter: EventEmitter) -> Self {
        Self { event_emitter }
    }
}

#[tonic::async_trait]
impl Nyx for Service {
    async fn hold(
        &self,
        _request: Request<mancer_common::pb::HoldRequest>,
    ) -> Result<HoldResponse> {
        self.event_emitter
            .emit(Event::HoldPlease)
            .await
            .map_err(|_| Status::unavailable("bridge closed"))?;
        Ok(Response::new(HoldResponse {}))
    }

    async fn resync_sessions(
        &self,
        _request: Request<mancer_common::pb::ResyncSessionsRequest>,
    ) -> Result<ResyncSessionsResponse> {
        self.event_emitter
            .emit(Event::ResyncSessions)
            .await
            .map_err(|_| Status::unavailable("bridge closed"))?;
        Ok(Response::new(ResyncSessionsResponse {}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hold_lands_on_the_bridge_channel() {
        let (event_emitter, mut received) = Event::pair();
        let service = Service::new(event_emitter);
        let response = Nyx::hold(&service, Request::new(mancer_common::pb::HoldRequest {})).await;
        assert!(response.is_ok(), "hold was not accepted");
        let event = received.recv().await;
        assert!(
            matches!(event, Some(Event::HoldPlease)),
            "hold did not land on the bridge channel: {event:?}"
        );
    }

    #[tokio::test]
    async fn hold_fails_when_the_bridge_is_gone() {
        let (event_emitter, received) = Event::pair();
        drop(received);
        let service = Service::new(event_emitter);
        let response = Nyx::hold(&service, Request::new(mancer_common::pb::HoldRequest {})).await;
        assert!(
            matches!(response, Err(status) if status.code() == tonic::Code::Unavailable),
            "hold was accepted after the bridge closed"
        );
    }

    #[tokio::test]
    async fn resync_sessions_lands_on_the_bridge_channel() {
        let (event_emitter, mut received) = Event::pair();
        let service = Service::new(event_emitter);
        let response = Nyx::resync_sessions(
            &service,
            Request::new(mancer_common::pb::ResyncSessionsRequest {}),
        )
        .await;
        assert!(response.is_ok(), "resync was not accepted");
        let event = received.recv().await;
        assert!(
            matches!(event, Some(Event::ResyncSessions)),
            "resync did not land on the bridge channel: {event:?}"
        );
    }

    #[tokio::test]
    async fn resync_sessions_fails_when_the_bridge_is_gone() {
        let (event_emitter, received) = Event::pair();
        drop(received);
        let service = Service::new(event_emitter);
        let response = Nyx::resync_sessions(
            &service,
            Request::new(mancer_common::pb::ResyncSessionsRequest {}),
        )
        .await;
        assert!(
            matches!(response, Err(status) if status.code() == tonic::Code::Unavailable),
            "resync was accepted after the bridge closed"
        );
    }
}
