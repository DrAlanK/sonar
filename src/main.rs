use dpi_tester::probe::ping_test_msg;

fn main() {
    let msg = ping_test_msg();
    println!("Ping test message: {}", msg);
}