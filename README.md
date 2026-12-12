# anchor-zen

![CI](https://img.shields.io/github/actions/workflow/status/0xN257/anchor-zen/ci.yml?branch=main&label=CI) ![Rust](https://img.shields.io/badge/rust-1.70+-DEA584) ![License](https://img.shields.io/github/license/0xN257/anchor-zen?color=blue) ![Version](https://img.shields.io/badge/version-1.11.2-green)

anchor-zen is a blazing-fast CLI tool written in safe Rust. It reads text files, processes each line with configurable transformations (trim whitespace, add line numbers), and writes results to a file or stdout. Uses Clap for argument parsing, Rayon for parallel processing, and Serde for configuration deserialization. Ships with integration tests via assert_cmd.

## Features

- Verbose mode with timing (Instant::now/elapsed) and line count
- Serde Serialize/Deserialize for structured configuration (Config struct)
- Single static binary with no runtime dependencies
- 100% safe Rust -- no unsafe blocks
- Stdin support: `cat file.txt | anchor-zen --output -`

## Prerequisites

- Rust 1.70 or higher (stable toolchain)
- Cargo (included with Rust)

## Installation

```bash
cargo install anchor_zen
# or from source
git clone https://github.com/0xN257/anchor-zen.git
cd anchor-zen && cargo build --release
```

## Usage

```bash
# Process a file with default settings
anchor_zen --input file.txt --output result.txt

# With verbose output and line numbering
anchor_zen -v --input file.txt
# => Processed 42 lines
# => Done in 1.23ms

# Process from stdin
cat file.txt | anchor_zen --output -
```

## Project Structure

```
anchor-zen/
├── src/main.rs
├── tests/integration_test.rs
├── Cargo.toml
├── README.md  LICENSE  CHANGELOG.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md
├── .github/
│   ├── workflows/ci.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md
│   │   └── feature_request.md
│   └── PULL_REQUEST_TEMPLATE.md
└── .gitignore
```

## Running Tests

```bash
cargo test
# with output
cargo test -- --nocapture
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

Quick start:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes and run tests (see [Running Tests](#running-tests) above)
4. Commit with a clear message: `git commit -am 'Add: my feature'`
5. Push to your fork: `git push origin feature/my-feature`
6. Open a Pull Request

Please ensure all tests pass before submitting a pull request.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for a list of changes and version history.

## License

This project is licensed under the GPL-3.0 -- see the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 zara ruiz.
