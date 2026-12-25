#![forbid(unsafe_code)]

mod error;
pub mod raw;
pub mod tcp;
pub mod udp;
pub mod version;

pub use error::Error;
pub use version::Version;

/// Mumble's default server port.
///
/// Source: Mumble's [`DEFAULT_MUMBLE_PORT`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/Net.h#L15-L17).
pub const DEFAULT_PORT: u16 = 64_738;
