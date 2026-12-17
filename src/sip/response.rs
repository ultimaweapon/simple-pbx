use thiserror::Error;
use tokio::net::{TcpStream, UdpSocket};

/// SIP response received from client connection or to be sent for the request received from our
/// server.
///
/// This will never received from our server since outbound requests always use TCP.
pub struct Response {
    transport: Transport,
}

impl Response {
    #[inline]
    pub(super) fn from_udp(sock: UdpSocket) -> Self {
        Self {
            transport: Transport::Udp(sock),
        }
    }

    #[inline]
    pub(super) fn from_tcp(sock: TcpStream) -> Self {
        Self {
            transport: Transport::Tcp(sock),
        }
    }

    #[inline]
    pub(super) fn from_client(sock: TcpStream) -> Self {
        Self {
            transport: Transport::Client(sock),
        }
    }

    /// # Panics
    /// If this response was received from our client.
    pub async fn send(self) -> Result<(), std::io::Error> {
        match self.transport {
            Transport::Udp(sock) => todo!(),
            Transport::Tcp(sock) => todo!(),
            Transport::Client(_) => {
                panic!("attempt to send a response received from our client");
            }
        }
    }
}

/// Encapsulates a socket to send [Response].
enum Transport {
    Udp(UdpSocket),
    Tcp(TcpStream),
    Client(TcpStream),
}

/// Reason why [Response] fails to construct.
#[derive(Debug, Error)]
pub enum ResponseError {
    #[error("couldn't send the request")]
    SendRequest(#[source] std::io::Error),
}
