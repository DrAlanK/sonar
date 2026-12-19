use std::time::{Duration, SystemTime};
use std::net::IpAddr;
use std::fmt;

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

impl Verdict {
    pub fn is_blocked(&self) -> bool {
        match self{
            Verdict::DnsPoisoned(_) | Verdict::Timeout | Verdict::Reset => true,
            Verdict::Refused | Verdict::DnsFail | Verdict::Unknown(_) | Verdict::Connected(_) => false
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Verdict::DnsPoisoned(ip) => write!(f, "DNS POISONED ({})", ip),
            Verdict::Timeout => write!(f, "TIMEOUT"),
            Verdict::DnsFail => write!(f, "DNS FAIL"),
            Verdict::Reset => write!(f, "RESET"),
            Verdict::Refused => write!(f, "REFUSED"),
            Verdict::Connected(d) => write!(f, "CONNECTED ({}ms)", d.as_millis()),
            Verdict::Unknown(msg) => write!(f, "UNKNOWN ({})", msg),
        }
    }
}

impl fmt::Display for ProbeResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:<28} | {}", self.target, self.verdict)
    }
}


#[test]
pub fn test_is_blocked(){
    assert!(Verdict::DnsPoisoned("10.10.34.35".parse().unwrap()).is_blocked());
    assert!(Verdict::Timeout.is_blocked());
    assert!(Verdict::Reset.is_blocked());
    assert!(!Verdict::Refused.is_blocked());
    assert!(!Verdict::DnsFail.is_blocked());
    assert!(!Verdict::Connected(Duration::from_millis(100)).is_blocked());
    assert!(!Verdict::Unknown("test".into()).is_blocked());
}

#[test]
pub fn test_display(){
    assert_eq!(format!("{}", Verdict::Connected(Duration::from_millis(42))),"CONNECTED (42ms)");
}