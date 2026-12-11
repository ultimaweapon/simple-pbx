pub use self::request::*;
pub use self::response::*;
pub use self::server::*;

pub(self) use self::epoll::*;

use rustc_hash::FxHashMap;
use std::cell::RefCell;

mod epoll;
mod request;
mod response;
mod server;

/// Global states for SIP stack.
#[derive(Default)]
pub struct Sip {
    udp_requests:
        RefCell<FxHashMap<u32, tokio::sync::oneshot::Sender<Result<Response, ResponseError>>>>,
}
