//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::StartupTime::Const: the bind instant cell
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

/// Wall-clock instant (`T{HH}:{MM}:{SS}Z`) when the Hickory server bound its
/// UDP socket; set once by `Init::Fn`.
pub(crate) static Const: OnceCell<String> = OnceCell::new();

use once_cell::sync::OnceCell;
