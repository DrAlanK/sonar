use std::net::TcpStream;
use std::time::Duration;
use std::net::ToSocketAddrs;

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
