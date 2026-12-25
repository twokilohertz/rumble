# rumble

> A Rust re-implementation of the Mumble protocol

This repository is a Cargo workspace containing:

- `rumble-proto`: Mumble 1.5 protobuf definitions and runtime-independent wire-format helpers.
- `rumble-client`: asynchronous client tools, initially a UDP ping client.

`protoc` is required to build `rumble-proto`.

```console
cargo test --workspace
cargo run -p rumble-client -- ping 127.0.0.1:64738
```
