use super::{Response, Sip};
use std::rc::Rc;
use tokio::net::{TcpStream, UdpSocket};

/// SIP request received via SIP server or to be sent from SIP client.
pub struct Request {
    sip: Rc<Sip>,
    transport: Option<Transport>,
}

impl Request {
    #[inline]
    pub fn new(sip: Rc<Sip>) -> Self {
        Self {
            sip,
            transport: None,
        }
    }

    /// # Panics
    /// If this request was not received from our server.
    #[inline]
    pub fn into_response(self) -> Response {
        match self.transport {
            Some(v) => todo!(),
            None => panic!("attempt to create a response for client request"),
        }
    }

    /// # Panics
    /// If this request was received from the server.
    pub async fn send(self) -> Response {
        if self.transport.is_some() {
            panic!("attemp to send a received request");
        }

        Response::from_client(todo!())
    }
}

/// Encapsulates a socket that our server used to received a [Request].
enum Transport {
    /// This must not be used to receive the data.
    Udp(UdpSocket),
    Tcp(TcpStream),
}
