use dpi_tester::probe;

fn main() {
    let result = probe::connect("google.com", 443);
    println!("google.com:443 → {}", result);
}
