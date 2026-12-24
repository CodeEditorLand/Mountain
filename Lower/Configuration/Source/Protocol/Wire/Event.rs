//! # Protocol::Wire::Event: emitted names against the declared registry
//!
//! ## Contract
//!
//! - `Declared::Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: reads
//!   `SkyEvent.rs` and returns the quoted values after `=> "`.
//! - `Emitted::Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: walks
//!   every file under `Configuration/Source` and collects the literal first
//!   argument of each `.emit(...)` call.
//! - `Missing::Fn(<Root>) -> Result<(Vec<String>, Vec<String>), Vec<String>>`:
//!   returns emitted-not-declared and declared-not-emitted names.
//! - `MUST NOT` count a name mentioned in a comment: emissions are read from
//!   parsed method calls.
//! - Refuses an unreadable registry, an empty registry or no emitted name with
//!   `Err` (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - `Emitted` skips files that cannot be read or parsed, so a missing file is
//!   not reported.
//! - Only a literal first argument to `.emit` is recorded.
//! - Reports the difference only; it does not decide which side is wrong.

pub mod Registry;

pub mod Declared;

pub mod Emitted;

pub mod Missing;

pub mod Collector;
