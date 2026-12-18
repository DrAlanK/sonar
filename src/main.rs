use dpi_tester::probe;

fn main() {
    let domains = vec![
        ("google.com", 443),
        ("google.com", 443),
        ("example.com", 80),
        ("nonexistentdomain.invalid", 8080),
        ("telegram.org", 8080),
        ("127.0.0.1", 9999),
        ("", 443),
        ("localhost", 8080),
        ("localhost", 80),
        ("10.255.255.1", 443),
    ];
    for domain in domains {
        let (host, port) = domain;
        match probe::probe(host, port) {
            Ok(result) => println!("{} -> {:?}", result.target, result.verdict),
            Err(e) => println!("Input error ({}:{}): {:?}", host, port, e),
        }
    }
}
