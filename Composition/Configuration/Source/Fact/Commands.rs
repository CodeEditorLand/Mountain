//! # MountainComposition::Fact::Commands: emit `Generated/Rest/Commands.rs` from Rest's command fact
//!
//! ## Contract
//!
//! - `EmitCommands(Directives)`: reads the typed `Command` rows of the shared
//!   `Target/Knowledge.redb` store through `Fn`, renders the command registry
//!   through `Store::Build::Emit::Command_Registry::Fn` (every current command
//!   id, sorted and deduplicated by id + side) and writes
//!   `Generated/Rest/Commands.rs` through `Out` (provenance +
//!   write-if-changed).
//! - `MUST` derive from the store's typed `Command` table, never from a
//!   generated JSON table, so every command id the current facts carry is
//!   emitted.
//! - `MUST` refuse a missing store (`Require_Fact`) and a table that cannot be
//!   read.
//! - `MUST NOT` hand-write ids: the rows come from the `Command` table and the
//!   rendering from `Store::Build::Emit::Command_Registry`.
//!
//! ## Limits
//!
//! - It does not regenerate facts; `Facts::Ensure::Auto` runs before the
//!   Mountain pipeline stages so the store rows are current.
//! - Rows with an empty id are not commands and are dropped by the emitter.

pub mod EmitCommands;

pub mod Facts;

pub mod File;

pub mod Fn;

/// The provenance producer stamped on the settled registry file; matches the
/// `Constructive::Registry` producer so the facts-tree emit gate compares
/// byte-identical banners.
pub const Producer: &str = "Model from Knowledge.redb";
