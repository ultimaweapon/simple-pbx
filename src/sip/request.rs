use super::{Response, ResponseError, Sip};
use std::num::NonZero;
use std::rc::Rc;
use tokio::net::{TcpStream, UdpSocket};

/// SIP request received via SIP server or to be sent from SIP client.
pub struct Request {
    sip: Rc<Sip>,
    ty: RequestType,
}

impl Request {
    /// Create a new outbound request.
    ///
    /// # Cancel safety
    /// This method is cancel safe.
    pub async fn new(
        sip: &Rc<Sip>,
        dest: &str,
        port: NonZero<u16>,
    ) -> Result<Self, std::io::Error> {
        let transport = TcpStream::connect((dest, port.get())).await?;

        Ok(Self {
            sip: sip.clone(),
            ty: RequestType::Outbound(transport),
        })
    }

    /// # Panics
    /// If this request is an outbound.
    #[inline]
    pub fn into_response(self) -> Response {
        match self.ty {
            RequestType::Inbound(v) => todo!(),
            RequestType::Outbound(_) => {
                panic!("attempt to create a response from outbound request");
            }
        }
    }

    /// # Panics
    /// If this request is an inbound.
    pub async fn send(self) -> Result<Response, ResponseError> {
        let transport = match self.ty {
            RequestType::Inbound(_) => panic!("attemp to send an inbound request"),
            RequestType::Outbound(v) => v,
        };

        Ok(Response::from_client(todo!()))
    }
}

/// Type of [Request].
enum RequestType {
    Inbound(Transport),
    Outbound(TcpStream),
}

/// Encapsulates a socket that our server used to received a [Request].
enum Transport {
    /// This must not be used to receive the data.
    Udp(UdpSocket),
    Tcp(TcpStream),
}
