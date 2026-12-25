# rumble-client

Async Rust client tools for Mumble, initially providing a UDP connectivity ping.

```console
cargo run -p rumble-client -- ping 127.0.0.1:64738
```

The optional `--timeout-ms` argument controls how long the client waits for a response (default: 3000 ms).
