use std::net::TcpStream;
use std::time::{Duration, Instant, SystemTime};
use std::net::ToSocketAddrs;
use std::io::ErrorKind;
use crate::verdict::{Verdict, ProbeResult, DpiError};
use std::net::{SocketAddr, IpAddr};


fn resolver(target: &str) -> Option<Vec<SocketAddr>> {
    let raw_to_socket_address = target.to_socket_addrs();
    let socket_addresses: Vec<SocketAddr> = match raw_to_socket_address {
        Ok(iter) => iter.collect(),
        Err(_) => return None
    };
    if socket_addresses.is_empty() {
        return None;
    }

    Some(socket_addresses)
}

fn validate(host: &str, port: u16) -> Result<(), DpiError> {
    if host.trim().is_empty() {
        return Err(DpiError::EmptyHost)
    }
    if port == 0 {
        return Err(DpiError::InvalidPort(port))
    }
    Ok(())
}

fn is_poisoned_ip(ip: IpAddr, host_is_domain: bool) -> bool {
    if host_is_domain && ip.is_loopback() {
        return true;
    }
    match ip {
        IpAddr::V4(ipv4) => {
            let octets = ipv4.octets();
            octets[0] == 10 && octets[1] == 10 && octets[2] == 34 
        }
        IpAddr::V6(_) => false,
    }
}

fn error_to_verdict(err: std::io::Error) -> Verdict {
    match err.kind() {
        ErrorKind::ConnectionRefused => Verdict::Refused,
        ErrorKind::ConnectionReset => Verdict::Reset,
        ErrorKind::TimedOut => Verdict::Timeout,
        _ => Verdict::Unknown(err.to_string()),
    }
}

fn tcp_connection(addr: &SocketAddr) -> Verdict {
    let timeout = Duration::from_secs(5);
    let start_time = Instant::now();
    let connection = TcpStream::connect_timeout(addr, timeout);
    match connection {
        Ok(_) => {
            let elapsed = start_time.elapsed();
            Verdict::Connected(elapsed)
        }
        Err(e) => error_to_verdict(e),
    }
}

pub fn probe(host: &str, port: u16) -> Result<ProbeResult, DpiError>{
    validate(host, port)?;

    let at = SystemTime::now();
    let target = format!("{}:{}", host, port);
    
    let addreses = match resolver(&target) {
        Some(addrs) => addrs,
        None => return Ok(ProbeResult {
            at,
            verdict: Verdict::DnsFail,
            target,
        }),
    };

    let host_is_domain = !host.eq_ignore_ascii_case("localhost") && host.parse::<IpAddr>().is_err();
    for addr in &addreses {
        if is_poisoned_ip(addr.ip(), host_is_domain) {
            return Ok(ProbeResult {
                target,
                verdict: Verdict::DnsPoisoned(addr.ip()),
                at,
            });
        }
    }

    let verdict = tcp_connection(&addreses[0]);

    Ok(ProbeResult { target, verdict, at })
}
