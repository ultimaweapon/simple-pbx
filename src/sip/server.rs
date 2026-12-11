use super::{Epoll, Request, Sip};
use std::net::{Ipv6Addr, SocketAddrV6};
use std::num::NonZero;
use std::rc::Rc;
use thiserror::Error;
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::select;

/// Provides methods to receive SIP requests.
pub struct Server {
    sip: Rc<Sip>,
    addr: SocketAddrV6,
    udp: UdpSocket,
    tcp: TcpListener,
    /// However, implementations MUST be able to handle messages up to the maximum datagram packet
    /// size. For UDP, this size is 65,535 bytes, including IP and UDP headers.
    buf: [u8; 0xFFFF],
    connections: Epoll<TcpStream>,
}

impl Server {
    pub async fn new(sip: &Rc<Sip>, port: NonZero<u16>) -> Result<Box<Self>, ServerError> {
        // For any port and interface that a server listens on for UDP, it MUST listen on that same
        // port and interface for TCP.
        let addr = SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, port.into(), 0, 0);
        let udp = UdpSocket::bind(&addr)
            .await
            .map_err(|e| ServerError::CreateUdp(addr, e))?;
        let tcp = TcpListener::bind(&addr)
            .await
            .map_err(|e| ServerError::CreateTcp(addr, e))?;
        let connections = Epoll::new().map_err(ServerError::CreateEpoll)?;

        Ok(Box::new(Self {
            sip: sip.clone(),
            addr,
            udp,
            tcp,
            buf: [0; _],
            connections,
        }))
    }

    #[inline]
    pub fn addr(&self) -> &SocketAddrV6 {
        &self.addr
    }

    /// # Cancel safety
    /// This method is cancel safe.
    pub async fn recv(&mut self) -> Result<Request, RecvError> {
        loop {
            select! {
                v = self.connections.wait() => match v {
                    Ok(v) => todo!(),
                    Err(e) => todo!(),
                },
                v = self.udp.recv_from(&mut self.buf) => match v {
                    Ok(v) => todo!(),
                    Err(e) => todo!(),
                },
                v = self.tcp.accept() => match v {
                    Ok((sock, _)) => {
                        // TCP_NODELAY is optional.
                        let _ = sock.set_nodelay(true);

                        if let Err(e) = self.connections.register(sock) {
                            return Err(RecvError::RegisterEpoll(e));
                        }

                        continue;
                    },
                    Err(e) => return Err(RecvError::AcceptTcp(e)),
                }
            }
        }
    }
}

/// Reason why [Server::new()] fails.
#[derive(Debug, Error)]
pub enum ServerError {
    #[error("couldn't create UDP server on {0}")]
    CreateUdp(SocketAddrV6, #[source] std::io::Error),

    #[error("couldn't create TCP server on {0}")]
    CreateTcp(SocketAddrV6, #[source] std::io::Error),

    #[error("couldn't create epoll instance")]
    CreateEpoll(#[source] std::io::Error),
}

/// Reason why [Server::recv()] fails.
#[derive(Debug, Error)]
pub enum RecvError {
    #[error("couldn't accept TCP connection")]
    AcceptTcp(#[source] std::io::Error),

    #[error("couldn't register TCP connection to epoll")]
    RegisterEpoll(#[source] std::io::Error),
}
