//! # Command::Registry: VSCode's command catalogue, generated from Knowledge.redb
//!
//! ## What this is
//!
//! The generated `Commands.rs` (written by `Build.rs` into `OUT_DIR`):
//! `DIGEST`, `COUNT`, `ALL`, `Known(Id)` and `Id::*` constants derived from
//! `Store::Command`.
//!
//! ## Why it exists
//!
//! Mountain used to hand-write VS Code command id strings. The catalogue now
//! comes from the derived Command fact, so a VS Code bump or a missing
//! registration fails the gate.
//!
//! ## What it refuses
//!
//! A literal VS Code command id in Mountain source: the build gate rejects it.
#![allow(non_upper_case_globals)]
include!(concat!(env!("OUT_DIR"), "/Commands.rs"));

include!(concat!(env!("OUT_DIR"), "/Routes.rs"));
