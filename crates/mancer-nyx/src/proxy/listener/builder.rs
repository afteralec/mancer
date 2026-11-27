use super::{listen, spawn, Command, Event, Listener, Protocol};
use crate::proxy::DEFAULT_TELNET_PORT;
use mancer_common::assets::Assets;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

#[derive(Debug)]
pub struct ListenerBuilder {
    protocol: Protocol,
    ip: IpAddr,
    port: u16,
}

impl ListenerBuilder {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) const fn protocol(mut self, protocol: Protocol) -> Self {
        self.protocol = protocol;
        self
    }

    pub(crate) const fn telnet(self) -> Self {
        self.protocol(Protocol::Telnet)
    }

    pub(crate) const fn websocket(self) -> Self {
        self.protocol(Protocol::WebSocket)
    }

    pub(crate) const fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    pub(crate) fn listen(self, assets: Assets) -> Listener {
        let protocol = self.protocol;
        let addr = SocketAddr::new(self.ip, self.port);

        let command_receiver = Command::receiver();
        let command_sender = command_receiver.sender();
        let event_receiver = Event::receiver();
        let event_emitter = event_receiver.emitter();

        let handle = spawn(listen(
            protocol,
            addr,
            assets,
            command_receiver,
            event_emitter,
        ));
        Listener::new(protocol, addr, handle, command_sender, event_receiver)
    }
}

impl Default for ListenerBuilder {
    fn default() -> Self {
        Self {
            protocol: Protocol::Telnet,
            ip: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            port: DEFAULT_TELNET_PORT,
        }
    }
}

pub fn builder() -> ListenerBuilder {
    ListenerBuilder::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};

    #[test]
    fn test_new() {
        let builder = ListenerBuilder::new();

        assert!(matches!(builder.protocol, Protocol::Telnet));
        assert_eq!(builder.ip, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        assert_eq!(builder.port, DEFAULT_TELNET_PORT);
    }

    #[test]
    fn test_default() {
        let builder = ListenerBuilder::default();

        assert!(matches!(builder.protocol, Protocol::Telnet));
        assert_eq!(builder.ip, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        assert_eq!(builder.port, DEFAULT_TELNET_PORT);
    }

    #[test]
    fn test_protocol() {
        let builder = ListenerBuilder::new().protocol(Protocol::WebSocket);
        assert!(matches!(builder.protocol, Protocol::WebSocket));

        let builder = ListenerBuilder::new().protocol(Protocol::Telnet);
        assert!(matches!(builder.protocol, Protocol::Telnet));
    }

    #[test]
    fn test_telnet() {
        let builder = ListenerBuilder::new().telnet();
        assert!(matches!(builder.protocol, Protocol::Telnet));
    }

    #[test]
    fn test_websocket() {
        let builder = ListenerBuilder::new().websocket();
        assert!(matches!(builder.protocol, Protocol::WebSocket));
    }

    #[test]
    fn test_port() {
        let builder = ListenerBuilder::new().port(3000);
        assert_eq!(builder.port, 3000);

        let builder = ListenerBuilder::new().port(8080);
        assert_eq!(builder.port, 8080);

        let builder = ListenerBuilder::new().port(65535);
        assert_eq!(builder.port, 65535);
    }

    #[test]
    fn test_builder_function() {
        let builder = builder();

        assert!(matches!(builder.protocol, Protocol::Telnet));
        assert_eq!(builder.ip, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        assert_eq!(builder.port, DEFAULT_TELNET_PORT);
    }

    #[test]
    fn test_method_chaining_websocket() {
        let builder = ListenerBuilder::new().websocket().port(9000);

        assert!(matches!(builder.protocol, Protocol::WebSocket));
        assert_eq!(builder.port, 9000);
        assert_eq!(builder.ip, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    }

    #[test]
    fn test_method_chaining_telnet() {
        let builder = ListenerBuilder::new().telnet().port(2323);

        assert!(matches!(builder.protocol, Protocol::Telnet));
        assert_eq!(builder.port, 2323);
        assert_eq!(builder.ip, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    }

    #[test]
    fn test_protocol_override() {
        let builder = ListenerBuilder::new().telnet().websocket();
        assert!(matches!(builder.protocol, Protocol::WebSocket));

        let builder = ListenerBuilder::new().websocket().telnet();
        assert!(matches!(builder.protocol, Protocol::Telnet));
    }

    #[test]
    fn test_port_override() {
        let builder = ListenerBuilder::new().port(3000).port(4000);

        assert_eq!(builder.port, 4000);
    }

    #[test]
    fn test_complex_chaining() {
        let builder = ListenerBuilder::new()
            .port(1234)
            .websocket()
            .port(5678)
            .telnet()
            .port(9999);

        assert!(matches!(builder.protocol, Protocol::Telnet));
        assert_eq!(builder.port, 9999);
        assert_eq!(builder.ip, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    }
}
