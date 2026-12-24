//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::StartupTime: when the DNS server bound
//!
//! ## Contract
//!
//! - `Const` is the single `OnceCell<String>` holding the bind instant;
//!   `Init::Fn` writes it once and `Get::Fn` reads it.
//! - `MUST` set the cell at most once: `OnceCell::set` ignores later writes.
//!
//! ## Limits
//!
//! - In-memory only; the value is not persisted across restarts.
//! - `Get::Fn` returns `unknown` before `Init::Fn` runs.
//!
//! Cohesive mechanism: `Const` is the one cell shared by `Get` and `Init`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Wall-clock instant cell.
pub mod Const;

/// Reads the recorded bind instant.
pub mod Get;

/// Records the bind instant once.
pub mod Init;
