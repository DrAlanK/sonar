use std::time::{Duration, SystemTime};
use std::net::IpAddr;

#[derive(Debug)]
pub enum Verdicts {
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
    pub verdict: Verdicts,
    pub target: String,
}

#[test]
fn testproberesult(){
    let probe = ProbeResult{
        at: SystemTime::now(),
        verdict: Verdicts::Connected(Duration::from_secs(1)),
        target: "1.1.1.1:443".to_string(),
    };
    println!("{:?}", probe);
}