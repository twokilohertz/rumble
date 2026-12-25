# rumble

> A Rust re-implementation of the Mumble protocol 🎧

> [!NOTE]
> This project is not associated or endorsed by the Mumble Developers or the Mumble project in any capacity. Please see [mumble.info](https://www.mumble.info/) for the original project and please consider [donating to the project](https://liberapay.com/mumble). 🤍

This repository is a Cargo workspace containing:

- `rumble-proto`: Mumble 1.5 protobuf definitions and runtime-independent wire-format helpers.
  - This should be used if you want direct low-level access to the Mumble protocol.
- `rumble-framework`: reusable asynchronous building blocks for Mumble clients, servers, monitoring tools, bots, etc.
  - If you're building a Mumble bot or similar, use this. This provides a higher-level of abstraction over the raw protocol.

## Building

### Prerequisites

`protoc` is required to build `rumble-proto` (and by extension, the other crates in this workspace which depend on it). This is usually obtained by installing [Google's protobuf](https://protobuf.dev/installation/) for your operating system.

### Debug, release & optimised builds

One may build the project in release mode with:

```console
cargo build --profile release
```

`--profile release` may be omitted for a debug build or substituted with `--profile optimised` for an optimised release build. **NOTE:** an optimised build will be _much_ slower than even a full release build. 

## Running

The `rumble-framework` crate contains some [example](./rumble-framework/examples/) applications for reference. You can run these applications directly from the project's root directory with:

```console
cargo run -p rumble-framework --example ping -- 127.0.0.1:64738
```

## Development

Generally, the only requirement for making changes to the project is installation of `protoc`, as mentioned in the build prerequisites. However, full development guidelines & workflows can be found in [CONTRIBUTING.md](./CONTRIBUTING.md).
