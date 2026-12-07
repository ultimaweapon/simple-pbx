use libc::{
    EPOLL_CLOEXEC, EPOLL_CTL_ADD, EPOLLIN, EPOLLONESHOT, close, epoll_create1, epoll_ctl,
    epoll_event,
};
use slab::Slab;
use std::ffi::c_int;
use std::io::Error;
use std::os::fd::AsRawFd;

/// Encapsulates an epoll FD.
pub struct Epoll<T> {
    fd: c_int,
    registered: Slab<T>,
}

impl<T> Epoll<T>
where
    T: AsRawFd,
{
    pub fn new() -> Result<Self, Error> {
        let fd = unsafe { epoll_create1(EPOLL_CLOEXEC) };

        if fd < 0 {
            return Err(Error::last_os_error());
        }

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

        if unsafe { epoll_ctl(self.fd, EPOLL_CTL_ADD, fd, &mut ev) < 0 } {
            return Err(Error::last_os_error());
        }

        Ok(())
    }
}

impl<T> Drop for Epoll<T> {
    fn drop(&mut self) {
        if unsafe { close(self.fd) < 0 } {
            let e = Error::last_os_error();

            panic!("failed to close epoll #{}: {}", self.fd, e);
        }
    }
}
