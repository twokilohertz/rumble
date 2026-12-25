# rumble-proto

Runtime-independent Mumble 1.5 protocol buffer types and wire-format helpers.

## Build requirement

`protoc` is required. The crate's `build.rs` uses `prost-build` to generate Rust types from the vendored definitions during compilation.

## Upstream attribution

The protobuf definitions and license in this crate are unmodified copies from [Mumble](https://github.com/mumble-voip/mumble), tag `v1.5.735`, commit `f9f2d1b63b15883a470d1abe184342fe509b6dfb`:

Mumble is copyright The Mumble Developers and is distributed under the BSD 3-Clause license. The complete upstream copyright and license text is retained in `proto/LICENSE`.
