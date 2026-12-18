use std::time::{Duration, SystemTime};
use std::net::IpAddr;

#[derive(Debug)]
pub enum Verdict {
    Connected(Duration),
    DnsPoisoned(IpAddr),
    DnsFail,
    Reset,
    Refused,
    Timeout,
    Unknown(String)
}

#[derive(Debug)]
pub struct ProbeResult {
    pub at: SystemTime,
    pub verdict: Verdict,
    pub target: String,
}

#[derive(Debug)]
pub enum DpiError {
    EmptyHost,
    InvalidPort(u16),
}
