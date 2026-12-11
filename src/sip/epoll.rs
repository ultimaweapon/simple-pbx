use libc::{
    EINTR, EPOLL_CLOEXEC, EPOLL_CTL_ADD, EPOLLIN, EPOLLONESHOT, epoll_create1, epoll_ctl,
    epoll_event, epoll_wait,
};
use slab::Slab;
use std::io::{Error, ErrorKind};
use std::mem::zeroed;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;

/// Encapsulates an epoll FD.
pub struct Epoll<T> {
    registered: Slab<T>, // Drop before epoll.
    fd: AsyncFd<OwnedFd>,
}

impl<T> Epoll<T>
where
    T: AsRawFd,
{
    pub fn new() -> Result<Self, Error> {
        // Create epoll instance.
        let fd = unsafe { epoll_create1(EPOLL_CLOEXEC) };
        let fd = if fd < 0 {
            return Err(Error::last_os_error());
        } else {
            unsafe { OwnedFd::from_raw_fd(fd) }
        };

        // Register with Tokio.
        let fd = unsafe { AsyncFd::register_with_interest(fd, Interest::READABLE)? };

        Ok(Self {
            fd,
            registered: Default::default(),
        })
    }

    pub fn register(&mut self, v: T) -> Result<(), Error> {
        let fd = v.as_raw_fd();
        let slot = self.registered.insert(v);
        let mut ev = epoll_event {
            events: (EPOLLIN | EPOLLONESHOT).cast_unsigned(),
            u64: slot.try_into().unwrap(),
        };

        if unsafe { epoll_ctl(self.fd.as_raw_fd(), EPOLL_CTL_ADD, fd, &mut ev) < 0 } {
            return Err(Error::last_os_error());
        }

        Ok(())
    }

    /// The returned `T` will be disable so you need to enable it before receive its event in a next
    /// call to [Self::wait()].
    ///
    /// # Cancel safety
    /// This method is cancel safe.
    pub async fn wait(&mut self) -> Result<T, Error> {
        loop {
            let mut g = self.fd.readable().await?;

            match g.try_io(|fd| Self::poll(fd.as_fd(), &mut self.registered)) {
                Ok(v) => break v,
                Err(_) => continue,
            }
        }
    }

    fn poll(fd: BorrowedFd, registered: &mut Slab<T>) -> Result<T, Error> {
        // Get ready FD.
        let mut ev = unsafe { zeroed() };
        let n = unsafe { epoll_wait(fd.as_raw_fd(), &mut ev, 1, 0) };

        if n < 0 {
            let e = Error::last_os_error();

            if e.raw_os_error() == Some(EINTR) {
                return Err(ErrorKind::WouldBlock.into());
            }

            return Err(e);
        } else if n == 0 {
            return Err(ErrorKind::WouldBlock.into());
        }

        // Take object.
        let slot = ev.u64.try_into().unwrap();

        Ok(registered.remove(slot))
    }
}
