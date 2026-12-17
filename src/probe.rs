use std::net::TcpStream;
use std::time::Duration;
use std::net::ToSocketAddrs;
use std::io;

fn resolver(addr: &str) -> Option<std::net::SocketAddr> {
    addr.to_socket_addrs().ok()?.next()
}
pub fn connect(domain: &str, port: u16) -> bool {
    let sock_addr = resolver(&format!("{}:{}", domain, port));
    match sock_addr {
        Some(addr) => {
            let timeout = Duration::from_secs(5);
            TcpStream::connect_timeout(&addr, timeout).is_ok()
        }
        None => false,
    }
}

pub fn probe_raw(host: &str, port: u16) -> Result<(), std::io::Error> {
    let socket_address = resolver(&format!("{}:{}", host, port)).ok_or(std::io::Error::new(std::io::ErrorKind::Other, "Failed to resolve address or unavailable"))?;
    let timeout = Duration::from_secs(3);
    let stream = TcpStream::connect_timeout(&socket_address, timeout);
    match stream {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}
