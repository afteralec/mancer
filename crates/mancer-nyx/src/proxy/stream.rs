use bytes::Buf;
use derive_more::{Display, From};
use futures::{SinkExt, StreamExt};
use nectar::{
    error::TelnetError, event::TelnetEvent, option::TelnetOption,
    subnegotiation::SubnegotiationType, TelnetCodec,
};
use std::fmt::Debug;
use tokio::net::TcpStream;
use tokio_util::codec::Framed;
use tokio_websockets::{error::Error as WebSocketError, WebSocketStream};

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, From, Display)]
pub enum Error {
    #[from]
    Io(std::io::Error),
    #[from]
    Telnet(TelnetError),
    #[from]
    WebSocket(WebSocketError),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Telnet(e) => Some(e),
            Self::WebSocket(e) => Some(e),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Input {
    Action(String),
    Nop,
}

#[derive(Debug)]
pub enum Stream {
    Telnet(Framed<TcpStream, TelnetCodec>),
    WebSocket(WebSocketStream<TcpStream>),
}

impl Stream {
    pub(crate) async fn write(&mut self, message: &str) -> Result<()> {
        match self {
            Self::Telnet(telnet_stream) => write_telnet(telnet_stream, message).await,
            Self::WebSocket(websocket_stream) => write_websocket(websocket_stream, message).await,
        }
    }

    pub(crate) async fn read(&mut self) -> Option<Input> {
        match self {
            Self::Telnet(telnet_stream) => read_telnet(telnet_stream).await,
            Self::WebSocket(websocket_stream) => read_websocket(websocket_stream).await,
        }
    }
}

async fn write_telnet(stream: &mut Framed<TcpStream, TelnetCodec>, message: &str) -> Result<()> {
    stream
        .send(TelnetEvent::Message(message.to_string()))
        .await?;
    Ok(())
}

async fn write_websocket(stream: &mut WebSocketStream<TcpStream>, payload: &str) -> Result<()> {
    // TODO: Encode this to binary
    // TODO: Essentially, this needs a codec to translate between events from the
    // TODO: socket and an understandable language, similar to GMCP but over the websocket
    stream
        .send(tokio_websockets::Message::text(payload.to_string()))
        .await?;
    Ok(())
}

async fn read_telnet(stream: &mut Framed<TcpStream, TelnetCodec>) -> Option<Input> {
    if let Some(Ok(event)) = stream.next().await {
        match event {
            TelnetEvent::Message(input) => {
                tracing::debug!("Telnet stream received message: {input}");
                Some(Input::Action(input))
            }
            TelnetEvent::Do(option) => {
                tracing::debug!("Got DO: {option:#?}");
                Some(Input::Nop)
            }
            TelnetEvent::Dont(option) => {
                tracing::debug!("Got DONT: {option:#?}");
                Some(Input::Nop)
            }
            TelnetEvent::Will(option) => {
                tracing::debug!("Got WILL: {option:#?}");
                Some(Input::Nop)
            }
            TelnetEvent::Wont(option) => {
                tracing::debug!("Got WONT: {option:#?}");
                Some(Input::Nop)
            }
            TelnetEvent::Nop => {
                tracing::debug!("Got NOP");
                Some(Input::Nop)
            }
            TelnetEvent::GoAhead => {
                tracing::debug!("Got GoAhead");
                Some(Input::Nop)
            }
            TelnetEvent::Subnegotiate(subnegotiation_type) => {
                if let SubnegotiationType::Unknown(TelnetOption::GMCP, bytes) = subnegotiation_type
                {
                    // TODO: Placeholder for handling GMCP input
                    tracing::debug!("GMCP: {bytes:#?}");
                } else {
                    tracing::debug!("Got Subnegotiate: {subnegotiation_type:?}");
                }
                Some(Input::Nop)
            }
            TelnetEvent::Character(byte) => {
                tracing::debug!("Got Character: {byte:#?}");
                Some(Input::Nop)
            }
            TelnetEvent::RawMessage(raw) => {
                tracing::debug!("Got RawMessage: {raw:#?}");
                Some(Input::Nop)
            }
        }
    } else {
        None
    }
}

async fn read_websocket(stream: &mut WebSocketStream<TcpStream>) -> Option<Input> {
    // TODO: Handle the error case here
    if let Some(Ok(message)) = stream.next().await {
        if message.is_binary() {
            let bytes: bytes::Bytes = message.into_payload().iter().copied().collect();
            let doc = bson::Document::from_reader(&mut bytes.reader()).ok()?;
            if let Ok(action) = doc.get_str("action") {
                return Some(Input::Action(action.to_owned()));
            }
        } else if message.is_text() {
            if let Some(text) = message.as_text() {
                return Some(Input::Action(text.to_string()));
            }
        }
    }

    tracing::debug!("WebSocket stream returned None - connection may be closed");
    None
}

#[cfg(test)]
mod tests {
    use super::{Error, Input, Stream};
    use bson::doc;
    use bytes::Bytes;
    use futures::{SinkExt, StreamExt};
    use nectar::{
        event::TelnetEvent, option::TelnetOption, subnegotiation::SubnegotiationType, TelnetCodec,
    };
    use std::{error::Error as StdError, future::Future, time::Duration};
    use tokio::{
        net::{TcpListener, TcpStream},
        task::JoinHandle,
        time::timeout,
    };
    use tokio_util::codec::Framed;
    use tokio_websockets::{Message, ServerBuilder};

    async fn create_test_server(
    ) -> Result<(TcpListener, std::net::SocketAddr), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        Ok((listener, addr))
    }

    async fn create_telnet_stream(
        addr: std::net::SocketAddr,
    ) -> Result<Stream, Box<dyn std::error::Error>> {
        let tcp_stream = TcpStream::connect(addr).await?;
        let framed = Framed::new(tcp_stream, TelnetCodec::new(8192));
        Ok(Stream::Telnet(framed))
    }

    async fn create_websocket_stream(
        addr: std::net::SocketAddr,
    ) -> Result<Stream, Box<dyn std::error::Error>> {
        let tcp_stream = TcpStream::connect(addr).await?;
        let server_builder = ServerBuilder::new();
        let (_, ws_stream) = server_builder.accept(tcp_stream).await?;
        Ok(Stream::WebSocket(ws_stream))
    }

    fn spawn<F>(f: F) -> JoinHandle<()>
    where
        F: Future<Output = Result<(), Box<dyn std::error::Error>>> + Send + 'static,
    {
        tokio::spawn(async move {
            if let Err(err) = f.await {
                // TODO: Find a way to get the session id here
                tracing::error!("Session task failed: {err:#?}");
            }
        })
    }

    #[tokio::test]
    async fn test_telnet_write_success() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let mut framed = Framed::new(stream, TelnetCodec::new(8192));

            if let Some(Ok(event)) = framed.next().await {
                match event {
                    TelnetEvent::Message(msg) => {
                        assert_eq!(msg, "\r\nHello, World!");
                    }
                    _ => panic!("Expected Message event"),
                }
            }

            Ok(())
        });

        let mut stream = create_telnet_stream(addr).await?;
        let result = stream.write("Hello, World!").await;

        assert!(result.is_ok());

        let _ = timeout(Duration::from_secs(1), server_handle).await;

        Ok(())
    }

    #[tokio::test]
    async fn test_telnet_read_message() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let mut framed = Framed::new(stream, TelnetCodec::new(8192));

            framed
                .send(TelnetEvent::Message("Test message".to_string()))
                .await?;

            Ok(())
        });

        let mut stream = create_telnet_stream(addr).await?;

        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        if let Some(Input::Action(msg)) = input {
            assert_eq!(msg, "Test message");
        } else {
            panic!("Expected Input::Action with 'Test message'");
        }

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    async fn test_telnet_read_do_option() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let mut framed = Framed::new(stream, TelnetCodec::new(8192));

            framed.send(TelnetEvent::Do(TelnetOption::Echo)).await?;

            Ok(())
        });

        let mut stream = create_telnet_stream(addr).await?;
        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        assert!(matches!(input, Some(Input::Nop)));

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    async fn test_telnet_read_will_option() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let mut framed = Framed::new(stream, TelnetCodec::new(8192));

            framed
                .send(TelnetEvent::Will(TelnetOption::SuppressGoAhead))
                .await?;

            Ok(())
        });

        let mut stream = create_telnet_stream(addr).await?;
        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        assert!(matches!(input, Some(Input::Nop)));

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    async fn test_telnet_read_gmcp_subnegotiation() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let mut framed = Framed::new(stream, TelnetCodec::new(8192));

            let gmcp_data: Bytes = b"Core.Hello { \"client\": \"test\" }".to_vec().into();
            framed
                .send(TelnetEvent::Subnegotiate(SubnegotiationType::Unknown(
                    TelnetOption::GMCP,
                    gmcp_data,
                )))
                .await?;

            Ok(())
        });

        let mut stream = create_telnet_stream(addr).await?;
        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        assert!(matches!(input, Some(Input::Nop)));

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    async fn test_telnet_read_nop_filtered_out() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let mut framed = Framed::new(stream, TelnetCodec::new(8192));

            framed.send(TelnetEvent::Nop).await?;
            framed
                .send(TelnetEvent::Message("After NOP".to_string()))
                .await?;

            Ok(())
        });

        let mut stream = create_telnet_stream(addr).await?;

        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        if let Some(Input::Action(msg)) = input {
            assert_eq!(msg, "After NOP");
        } else {
            panic!("Expected Input::Action with 'After NOP', but got: {input:?}");
        }

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "WebSocket handshake is too complex to test in unit tests"]
    async fn test_websocket_write_success() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let server_builder = ServerBuilder::new();
            let (_, mut ws_stream) = server_builder.accept(stream).await?;

            if let Some(Ok(message)) = ws_stream.next().await {
                if let Some(text) = message.as_text() {
                    assert_eq!(text, "\r\nHello, WebSocket!");
                } else {
                    panic!("Expected text message");
                }
            }

            Ok(())
        });

        let mut stream = create_websocket_stream(addr).await?;
        let result = stream.write("Hello, WebSocket!").await;

        assert!(result.is_ok());

        let _ = timeout(Duration::from_secs(1), server_handle).await;

        Ok(())
    }

    #[tokio::test]
    #[ignore = "WebSocket handshake is complex to test in unit tests"]
    async fn test_websocket_read_text_message() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let server_builder = ServerBuilder::new();
            let (_, mut ws_stream) = server_builder.accept(stream).await?;

            ws_stream
                .send(Message::text("Test WebSocket message"))
                .await?;

            Ok(())
        });

        let mut stream = create_websocket_stream(addr).await?;

        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        if let Some(Input::Action(msg)) = input {
            assert_eq!(msg, "Test WebSocket message");
        } else {
            panic!("Expected Input::Action with 'Test WebSocket message'");
        }

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "WebSocket handshake is complex to test in unit tests"]
    async fn test_websocket_read_binary_bson_message() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let server_builder = ServerBuilder::new();
            let (_, mut ws_stream) = server_builder.accept(stream).await?;

            let doc = doc! { "action": "test_action" };
            let mut buf = Vec::new();
            doc.to_writer(&mut buf)?;

            ws_stream.send(Message::binary(buf)).await?;

            Ok(())
        });

        let mut stream = create_websocket_stream(addr).await?;

        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        if let Some(Input::Action(action)) = input {
            assert_eq!(action, "test_action");
        } else {
            panic!("Expected Input::Action with 'test_action'");
        }

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "WebSocket handshake is complex to test in unit tests"]
    async fn test_websocket_read_invalid_binary_message() -> Result<(), Box<dyn std::error::Error>>
    {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let server_builder = ServerBuilder::new();
            let (_, mut ws_stream) = server_builder.accept(stream).await?;

            ws_stream
                .send(Message::binary(vec![0xFF, 0xFF, 0xFF]))
                .await?;

            Ok(())
        });

        let mut stream = create_websocket_stream(addr).await?;

        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        assert!(input.is_none());

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    #[ignore = "WebSocket handshake is complex to test in unit tests"]
    async fn test_websocket_read_bson_without_action_field(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            let server_builder = ServerBuilder::new();
            let (_, mut ws_stream) = server_builder.accept(stream).await?;

            let doc = doc! { "other_field": "some_value" };
            let mut buf = Vec::new();
            doc.to_writer(&mut buf)?;

            ws_stream.send(Message::binary(buf)).await?;

            Ok(())
        });

        let mut stream = create_websocket_stream(addr).await?;

        let input = timeout(Duration::from_secs(1), stream.read()).await?;

        assert!(input.is_none());

        let _ = server_handle.await;
        Ok(())
    }

    #[tokio::test]
    async fn test_stream_connection_closed() -> Result<(), Box<dyn std::error::Error>> {
        let (listener, addr) = create_test_server().await?;

        let server_handle = spawn(async move {
            let (stream, _) = listener.accept().await?;
            drop(stream);

            Ok(())
        });

        let mut stream = create_telnet_stream(addr).await?;

        let _ = server_handle.await;

        let input = timeout(Duration::from_secs(1), stream.read()).await?;
        assert!(input.is_none());

        Ok(())
    }

    #[tokio::test]
    async fn test_error_display() {
        let io_error =
            std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "Connection refused");
        let stream_error = Error::Io(io_error);

        let display = format!("{stream_error}");
        assert!(display.contains("Connection refused"));
    }

    #[tokio::test]
    async fn test_error_source() {
        let io_error =
            std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "Connection refused");
        let stream_error = Error::Io(io_error);

        assert!(StdError::source(&stream_error).is_some());
    }

    #[tokio::test]
    async fn test_input_equality() {
        let action1 = Input::Action("test".to_string());
        let action2 = Input::Action("test".to_string());
        let action3 = Input::Action("different".to_string());
        let nop1 = Input::Nop;
        let nop2 = Input::Nop;

        assert_eq!(action1, action2);
        assert_ne!(action1, action3);
        assert_eq!(nop1, nop2);
        assert_ne!(action1, nop1);
    }

    #[tokio::test]
    async fn test_input_clone() {
        let action = Input::Action("test".to_string());
        let cloned = action.clone();

        assert_eq!(action, cloned);

        let nop = Input::Nop;
        let cloned_nop = nop.clone();

        assert_eq!(nop, cloned_nop);
    }
}
