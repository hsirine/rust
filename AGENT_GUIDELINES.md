This file provides guidance to the Code agent when working with code in this repository.

## Project Overview

This is a minimal Rust scaffold project (`rust_scaffold`) set up with Cargo. The project follows a library-binary architecture where the main logic lives in `src/lib.rs` and is used by the binary in `src/main.rs`.

## Build and Development Commands

**Build the project:**
```bash
cargo build
```

**Run the application:**
```bash
cargo run
```

**Run tests:**
```bash
cargo test
```

**Run a single test:**
```bash
cargo test <test_name>
```

**Lint with Clippy:**
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Note: The CI pipeline enforces zero warnings with Clippy.

## Architecture

- **src/lib.rs**: Contains the library code and associated tests. All public functions should be implemented here.
- **src/main.rs**: Binary entry point that imports and uses functions from the library crate.

This separation allows the library to be used both as a standalone binary and potentially as a library crate in other projects.

## CI/CD

The project uses GitLab CI with two stages:
- **test**: Runs `cargo test --verbose`
- **lint**: Runs `cargo clippy` with warnings treated as errors

Both stages only run on merge request events.

## Guidelines

- The repository is hosted on GitLab. A `.gitlab-ci.yml` file should be present
  and updated when necessary.
- Always run the `cargo fmt` command before committing.
