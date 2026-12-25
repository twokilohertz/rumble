# Contributing to `rumble`

## Prerequisites

In order to build `rumble-proto` (and by extension all crates that depend on it), `protoc` (the Google Protobuf compiler) will need to be installed & available in your `PATH`. This can usually be done by installing `protobuf`/`protoc` from your system's package manager, or manual installation by following the official documentation at [protobuf.dev](https://protobuf.dev/installation/).

## Project structure

### Top-level crates

- `rumble-proto` - direct access to the Mumble protocol primitives, built from the official Protobuf definitions
- `rumble-framework` - higher-level abstractions over the protocol, used for building client & server applications

### Tests

In general this project follows the conventions laid out in [section 11.3. of the Rust book](https://doc.rust-lang.org/book/ch11-03-test-organization.html): unit tests live close to the code they're testing, ideally in the same source file. Integration tests live in a separate `tests/` directory for a given crate. If you make changes to the code, the tests should be re-run & any new cases should have corresponding new tests written for them.

#### Running tests

```console
cargo test --workspace
```

### Linting

```console
cargo clippy --workspace --all-targets -- -D warnings
```

### Code style & formatting

The formatter can be run with:

```console
cargo fmt --all -- --check
```

Furthermore, you must ensure that there are no ambiguous non-ASCII characters in source files (read: _no em dashes_). This can be verified by using ripgrep/grep to check for non-ASCII characters:

- ripgrep - `rg -n -g '*.rs' '[^\x00-\x7F]' .`
- grep - `grep -RInP --include='*.rs' '[^\x00-\x7F]' .`

Evidently, non-latin characters which end up outside of the ASCII range & emojis are permitted, where appropriate.

## Use of AI models for assisting development

Use of AI models for development of the project is _allowed_ with the exception of prose. This means that AI-written commit messages are acceptable, as long as the full commit body is not overly verbose. However, issues & pull requests raised **MUST NOT** include AI-written prose. It is the author's responsibility to ensure they understand the statements & changes they are making.

## Raising issues, making commits & submitting a pull request

### Commits

This project follows the guidelines for commit messages specified in [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).

### Issues

When raising an issue, ensure that you include the version of the software the issue relates to & the operating system (including build version for Microsoft Windows systems & kernel version for macOS/Linux systems) the software was running on. Include a description of the problem, the expected behaviour and the actual behaviour.

### Pull requests

The pull request description should include a summary of the changes being made & why. Tests, clippy & the formatter must all pass.
