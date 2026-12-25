# rumble

> A Rust re-implementation of the Mumble protocol

This repository is a Cargo workspace containing:

- `rumble-proto`: Mumble 1.5 protobuf definitions and runtime-independent wire-format helpers.
- `rumble-framework`: reusable asynchronous building blocks for Mumble clients, servers, monitoring tools, and bots.

`rumble-proto` provides closer-to-the-wire control, while `rumble-framework` provides higher-level abstractions built upon it.

`protoc` is required to build `rumble-proto`.

```console
cargo test --workspace
cargo run -p rumble-framework --example ping -- 127.0.0.1:64738
```
