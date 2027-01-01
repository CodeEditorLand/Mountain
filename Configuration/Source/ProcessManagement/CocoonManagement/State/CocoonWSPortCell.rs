//! # LibraryMountain::ProcessManagement::CocoonManagement::State::CocoonWSPortCell: WebSocket port cell
//!
//! ## Contract
//!
//! - `Const`: per-spawn WebSocket port cell, filled once by
//!   `WebSocket::InitializeWsConfig::Fn`.
//!
//! ## Limits
//!
//! - Written once; later calls leave the cell unchanged.

/// Per-spawn WebSocket port cell, filled once by `InitializeWsConfig`.
pub(crate) static Const: OnceLock<u16> = OnceLock::new();

use std::sync::OnceLock;
