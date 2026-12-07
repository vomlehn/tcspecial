//! Sockets: what the standard library's do not offer -- a datagram's whole
//! length, a datagram discarded without waiting -- and, on Linux alone,
//! Unix-domain sockets, named by a path, or by a name in Linux's abstract
//! namespace, rather than by an address. A browser's sockets are all the
//! page's own, and named by address.
//!
//! For Unix-domain sockets the standard library's types are the interface,
//! re-exported here so that no other crate names `std::os::unix`; what it
//! has no call for -- Linux's autobind, a socket file's kind -- is here
//! beside them.

/// Everything the standard library's `net` has, which on Linux is the
/// interface: what is below is what it does not have.
pub use std::net::*;

pub use std::os::unix::net::SocketAddr as UnixSocketAddr;
pub use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};

/// Binds a socket to a name the kernel chooses in the abstract namespace.
///
/// Linux's autobind: a bind that gives the address family and no name. The
/// name is unique, so two sockets never contend for one, and it is not a
/// file, so nothing outlives the socket. The standard library has no call
/// for it.
///
/// # Arguments
///
/// * `socket` - The unbound socket to bind.
///
/// # Errors
///
/// What `bind` failed with.
pub fn autobind(socket: &UnixDatagram) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;

    // SAFETY: an all-zero sockaddr_un is a valid value of it, and bind reads
    // only the family from it, the length given covering nothing more.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let length = std::mem::size_of::<libc::sa_family_t>() as libc::socklen_t;
    // SAFETY: the descriptor is the socket's own and open for as long as it
    // is borrowed, and the address is valid for the length given.
    let bound = unsafe {
        libc::bind(
            socket.as_raw_fd(),
            &address as *const libc::sockaddr_un as *const libc::sockaddr,
            length,
        )
    };
    if bound == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// The name a socket address has in the abstract namespace, where it has
/// one.
///
/// # Arguments
///
/// * `address` - The address.
///
/// # Returns
///
/// The name's bytes, or `None` for a path or an unnamed socket.
pub fn abstract_name(address: &UnixSocketAddr) -> Option<&[u8]> {
    use std::os::linux::net::SocketAddrExt;

    address.as_abstract_name()
}

/// A socket address in the abstract namespace.
///
/// # Arguments
///
/// * `name` - The name's bytes.
///
/// # Returns
///
/// The address.
///
/// # Errors
///
/// What the standard library said of a name too long.
pub fn abstract_address(name: &[u8]) -> std::io::Result<UnixSocketAddr> {
    use std::os::linux::net::SocketAddrExt;

    UnixSocketAddr::from_abstract_name(name)
}

/// Whether what the file system says of a file is that it is a socket.
///
/// # Arguments
///
/// * `found` - The file's metadata.
///
/// # Returns
///
/// `true` where it is one.
pub fn is_a_socket(found: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::FileTypeExt;

    found.file_type().is_socket()
}

/// The system's numbers for address families and socket types, for code
/// that converts its own names for them to the system's.
pub mod numbers {
    pub use libc::{
        AF_DECnet, AF_ALG, AF_APPLETALK, AF_AX25, AF_BLUETOOTH, AF_CAN, AF_IB,
        AF_INET, AF_INET6, AF_IPX, AF_KEY, AF_LLC, AF_MPLS, AF_NETLINK,
        AF_PACKET, AF_PPPOX, AF_RDS, AF_TIPC, AF_UNIX, AF_VSOCK, AF_X25,
        AF_XDP, SOCK_DGRAM, SOCK_RAW, SOCK_SEQPACKET, SOCK_STREAM,
    };
}

/// Reads one datagram, and says how long it was rather than how much of it
/// fitted, so that one cut short is told from one that happened to fill
/// the buffer.
///
/// # Arguments
///
/// * `socket` - The socket.
/// * `into`   - Where as much of it as fits goes.
///
/// # Returns
///
/// The datagram's whole length, which may be more than `into` holds.
///
/// # Errors
///
/// What the system said.
pub fn receive_whole_length(
    socket: &std::net::UdpSocket,
    into: &mut [u8],
) -> std::io::Result<usize> {
    use std::os::fd::AsRawFd;

    // SAFETY: recv needs an open socket and a buffer writable for the length
    // it is given: the socket is borrowed, and the buffer and its length are
    // both `into`'s. MSG_TRUNC changes what is returned, not how much is
    // written.
    let got = unsafe {
        libc::recv(
            socket.as_raw_fd(),
            into.as_mut_ptr().cast(),
            into.len(),
            libc::MSG_TRUNC,
        )
    };
    usize::try_from(got).map_err(|_| std::io::Error::last_os_error())
}

/// Reads one datagram, and says how long it was rather than how much of it
/// fitted, and where it came from: [`receive_whole_length`] for a socket
/// that answers whoever spoke.
///
/// # Arguments
///
/// * `socket` - The socket.
/// * `into`   - Where as much of it as fits goes.
///
/// # Returns
///
/// The datagram's whole length, which may be more than `into` holds, and
/// its sender.
///
/// # Errors
///
/// What the system said; `InvalidData` for a sender of a family no UDP
/// socket has.
pub fn receive_from_whole_length(
    socket: &std::net::UdpSocket,
    into: &mut [u8],
) -> std::io::Result<(usize, SocketAddr)> {
    use std::os::fd::AsRawFd;

    // SAFETY: an all-zero sockaddr_storage is a valid value of it.
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
    let mut from_len = libc::socklen_t::try_from(std::mem::size_of_val(&from))
        .expect("a sockaddr_storage's size fits a socklen_t");
    // SAFETY: recvfrom needs an open socket, a buffer writable for the
    // length it is given, and room for the sender of the length it is
    // given: the socket is borrowed, the buffer and its length are both
    // `into`'s, and the sender's room and length are both `from`'s.
    // MSG_TRUNC changes what is returned, not how much is written.
    let got = unsafe {
        libc::recvfrom(
            socket.as_raw_fd(),
            into.as_mut_ptr().cast(),
            into.len(),
            libc::MSG_TRUNC,
            std::ptr::addr_of_mut!(from).cast(),
            &mut from_len,
        )
    };
    let whole =
        usize::try_from(got).map_err(|_| std::io::Error::last_os_error())?;
    Ok((whole, sender_of(&from)?))
}

/// The address a datagram came from, as the system wrote it.
///
/// # Arguments
///
/// * `from` - What `recvfrom` wrote.
///
/// # Returns
///
/// The address.
///
/// # Errors
///
/// `InvalidData` for a family other than IPv4's and IPv6's.
fn sender_of(from: &libc::sockaddr_storage) -> std::io::Result<SocketAddr> {
    match libc::c_int::from(from.ss_family) {
        libc::AF_INET => {
            // SAFETY: the family says the storage holds a sockaddr_in,
            // which is smaller than it and no more strictly aligned.
            let v4 = unsafe {
                &*std::ptr::from_ref(from).cast::<libc::sockaddr_in>()
            };
            Ok(SocketAddr::V4(SocketAddrV4::new(
                Ipv4Addr::from(u32::from_be(v4.sin_addr.s_addr)),
                u16::from_be(v4.sin_port),
            )))
        }
        libc::AF_INET6 => {
            // SAFETY: the family says the storage holds a sockaddr_in6,
            // which is smaller than it and no more strictly aligned.
            let v6 = unsafe {
                &*std::ptr::from_ref(from).cast::<libc::sockaddr_in6>()
            };
            Ok(SocketAddr::V6(SocketAddrV6::new(
                Ipv6Addr::from(v6.sin6_addr.s6_addr),
                u16::from_be(v6.sin6_port),
                u32::from_be(v6.sin6_flowinfo),
                v6.sin6_scope_id,
            )))
        }
        family => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("a datagram from an address of family {family}"),
        )),
    }
}

/// Takes one datagram that is waiting on a socket and throws it away,
/// without waiting and without changing how the socket's other readers
/// read it.
///
/// # Arguments
///
/// * `source` - The socket, which its owner keeps open for the call.
///
/// # Returns
///
/// Whether one was waiting.
///
/// # Errors
///
/// What the system said, other than that nothing was waiting.
pub fn discard_one(
    source: crate::linux::wait::Source,
) -> std::io::Result<bool> {
    // One byte of room: with MSG_TRUNC the rest of a datagram is discarded,
    // which is all that is wanted of it.
    let mut room = [0u8; 1];
    loop {
        // SAFETY: recv needs an open socket and a buffer writable for the
        // length it is given; the caller keeps the socket open, and the
        // buffer is `room`, with its length.
        let got = unsafe {
            libc::recv(
                source.raw_fd(),
                room.as_mut_ptr().cast(),
                room.len(),
                libc::MSG_DONTWAIT | libc::MSG_TRUNC,
            )
        };
        if got >= 0 {
            return Ok(true);
        }
        let e = std::io::Error::last_os_error();
        match e.kind() {
            std::io::ErrorKind::Interrupted => continue,
            std::io::ErrorKind::WouldBlock => return Ok(false),
            _ => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A datagram longer than the room for it says its whole length and its
    /// sender, over IPv4 and over IPv6.
    #[test]
    fn a_datagram_cut_short_says_how_long_it_was_and_who_sent_it() {
        for host in ["127.0.0.1:0", "[::1]:0"] {
            let Ok(to) = UdpSocket::bind(host) else {
                // A host with no IPv6 loopback has nothing to test it on.
                continue;
            };
            let from = UdpSocket::bind(host).expect("a sender");
            from.send_to(&[7; 100], to.local_addr().expect("bound"))
                .expect("sent");
            let mut room = [0u8; 10];
            let (whole, sender) =
                receive_from_whole_length(&to, &mut room).expect("read");
            assert_eq!(whole, 100, "over {host}");
            assert_eq!(sender, from.local_addr().expect("bound"), "{host}");
            assert_eq!(room, [7; 10]);
        }
    }
}
