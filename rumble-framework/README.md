# rumble-framework

Asynchronous framework for interacting with the Mumble protocol.

The crate builds on `rumble-proto`, which remains responsible for protobuf definitions and wire-format helpers.

## Ping example

```console
cargo run -p rumble-framework --example ping -- 127.0.0.1:64738
```

The optional `--timeout-ms` argument controls how long the client waits for a response (default: 3000 ms).
