# dpi-tester

A lightweight, zero-dependency network probing and DPI (Deep Packet Inspection) diagnostic engine written in Rust.

`dpi-tester` is designed both as a reusable Rust library (`dpi_tester`) and a CLI tool to identify *why* a connection fails—distinguishing between DNS poisoning, DNS failures, TCP resets, timeouts, and refused connections—and collect structured network diagnostics.

## Current Capabilities (`v0.1.0-alpha`)

- **Pure `std` Rust Core:** Zero external dependencies for fast compilation and cross-platform portability.
- **DNS Poisoning Detection:** Resolves all returned DNS addresses and flags known spoofed/poisoned ranges (e.g., `10.10.34.x` and unexpected loopback responses on domains).
- **Structured Network Verdicts:** Classifies every probe into clear diagnostic states instead of simple pass/fail booleans:
  - `Connected(Duration)` — TCP handshake succeeded with measured latency
  - `DnsPoisoned(IpAddr)` — DNS returned a suspicious/hijacked IP
  - `DnsFail` — Domain failed to resolve
  - `Timeout` — Connection timed out (silent drop / blackhole)
  - `Reset` — Connection reset by peer or middlebox (`RST`)
  - `Refused` — Target port actively refused the connection
  - `Unknown(String)` — Uncategorized OS/network error
- **Timestamped Results:** Every run produces a `ProbeResult` containing `target`, `verdict`, and `at` (`SystemTime`) ready for dataset collection.

## Project Structure

```text
src/
├── main.rs      # CLI entry point
├── lib.rs       # Public library API
├── probe.rs     # Input validation, DNS resolution, poisoning checks, and TCP probing
├── verdict.rs   # Verdict, ProbeResult, and DpiError definitions
└── mutator.rs   # Payload splitting & DPI evasion strategies (upcoming)