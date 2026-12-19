# Sonar (`dpi-tester`)

A lightweight, zero-dependency network probing and DPI (Deep Packet Inspection) diagnostic engine written in Rust.

`Sonar` (`dpi-tester`) is designed both as a reusable Rust library (`dpi_tester`) and a CLI tool to identify *why* a connection fails—distinguishing between DNS poisoning, DNS failures, TCP resets, timeouts, and refused connections—and collect structured network diagnostics.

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
```

## Quick Start

Requires [Rust](https://www.rust-lang.org/tools/install) (edition 2021+).

```bash
git clone [https://github.com/DrAlanK/sonar.git](https://github.com/DrAlanK/sonar.git)
cd sonar
cargo run
```

Run tests:

```bash
cargo test
```

## Roadmap

- **v0.1.0-alpha (Current):** Synchronous TCP/DNS probe engine, poisoning detection, structured `ProbeResult`, and clean `Display` formatting.
- **v0.2.0:** Dynamic TLS `ClientHello` builder, `mutator` payload fragmentation strategies (TCP split, TLS record split, SNI positioning), and strategy ranking.
- **v0.3.0:** Async concurrency via `tokio`, CIDR IP range scanner, raw DNS resolver scanner, and JSON/CSV dataset export.

## License & Additional Terms

This project is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)** — see the `LICENSE` file for the full license text.

In addition to the terms of GNU AGPLv3, the following **Additional Terms apply under Section 7 of AGPLv3**:

1. **Preservation of Attribution (Section 7(b)):** Any copy, fork, redistribution, or derivative work must preserve all original author attributions (`DrAlanK`), copyright notices, and credit to the **Sonar (`dpi-tester`)** project intact across source files, documentation, and user-facing legal notices.
2. **No Engine Rebranding or Misrepresentation of Origin (Sections 7(c) & 7(e)):** You may not strip, obscure, or rebrand the underlying **Sonar (`dpi-tester`)** engine identity to present it as your own original engine. Modified versions must be clearly marked as modified derivatives and must explicitly retain attribution to the original **Sonar (`dpi-tester`)** engine. No trademark or brand rights are granted to use the original project or author names to endorse derivative products.