#![forbid(unsafe_code)]

//! Higher-level, asynchronous building blocks for Mumble applications.
//!
//! This crate provides reusable client functionality built on
//! [`rumble_proto`], while keeping wire-format definitions and helpers in the
//! proto crate. Applications can use these abstractions directly or combine
//! them with [`rumble_proto`] for closer-to-the-wire control.

pub mod client;

pub use client::{Error, PingOutcome, ping};
