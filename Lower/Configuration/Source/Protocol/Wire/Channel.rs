//! # Protocol::Wire::Channel: the channel namespace, beside the Track namespace
//!
//! ## Contract
//!
//! - `Declared::Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: reads
//!   Common's channel table and returns each `namespace:name` wire.
//! - `Scanned::Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: lexical
//!   scan of quoted `namespace:name` strings in the dispatch file (candidate
//!   set).
//! - `Missing::Fn(<Root>) -> Result<(usize, Vec<String>, Vec<String>),
//!   Vec<String>>`: returns the declared count, dispatched-not-declared and
//!   declared-not-dispatched using `Wire::Dispatch::Fn::Fn`.
//! - `Shared::Fn(<Root>, <Operation>) -> Result<(usize, Vec<String>),
//!   Vec<String>>`: returns the declared count and the operation names present
//!   in the channel table.
//! - `MUST NOT` treat a name present in both sets as an alias of the other.
//! - Refuses an empty channel table or dispatch scan with `Err` naming the
//!   source (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - `Scanned` is a text scan and not authoritative; `Protocol::Wire::Dispatch`
//!   reads the match arms, including `Store::Foundation::Vocabulary::IPC`
//!   constant arms resolved through the `Vocabulary` module tree.
//! - Compares Common with Track only; Mountain's IPC dispatch is a separate
//!   table this reader does not claim to understand.
//! - Reports differences only; it does not decide which side is wrong.
//!
//! Because: an IPC channel names a transport route and a Track method names
//! a handler selection; they are different protocols, not aliases.

pub mod Source;

pub mod Declared;

pub mod Dispatch;

pub mod Scanned;

pub mod Missing;

pub mod Shared;
