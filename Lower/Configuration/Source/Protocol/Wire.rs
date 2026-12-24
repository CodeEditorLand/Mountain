//! # Protocol::Wire: the wire contract read from its declarations
//!
//! ## Contract
//!
//! - Declares the wire readers: `Capability`, `Channel`, `Codec`, `Contract`,
//!   `Dispatch`, `Encoding` and `Event`.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Capability;

pub mod Channel;

pub mod Codec;

pub mod Contract;

pub mod Dispatch;

pub mod Encoding;

pub mod Event;
