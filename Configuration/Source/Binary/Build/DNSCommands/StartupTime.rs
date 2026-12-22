//! # LibraryMountain::Binary::Build::DNSCommands::StartupTime: when the DNS server bound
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

use once_cell::sync::OnceCell;

/// Wall-clock instant (`T{HH}:{MM}:{SS}Z`) when the Hickory server bound its
/// UDP socket; set once by `Init::Fn`.
pub(crate) static Const:OnceCell<String> = OnceCell::new();

/// Reads the recorded bind instant.
pub mod Get;

/// Records the bind instant once.
pub mod Init;
