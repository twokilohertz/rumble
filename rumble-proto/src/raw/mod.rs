//! Low-level generated protobuf types.
//!
//! Most consumers should use the safe [`crate::tcp`] and [`crate::udp`] APIs.
//! These modules are an escape hatch for messages that have not been wrapped yet.

pub mod tcp;
pub mod udp;
