use super::Sip;
use std::rc::Rc;
use tokio::net::{TcpStream, UdpSocket};

/// SIP request received via proxy server or to be sent from a client.
pub struct Request {
    sip: Rc<Sip>,
    udp: UdpSocket, // This must not be used to receive the data.
    tcp: Option<TcpStream>,
}
