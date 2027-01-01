//! # LibraryMountain::ProcessManagement::CocoonManagement::State::CocoonWSSecretCell: WebSocket secret cell
//!
//! ## Contract
//!
//! - `Const`: per-spawn WebSocket shared-secret cell, filled once by
//!   `WebSocket::InitializeWsConfig::Fn`.
//!
//! ## Limits
//!
//! - Written once; later calls leave the cell unchanged.

/// Per-spawn WebSocket shared-secret cell, filled once by
/// `InitializeWsConfig`.
pub(crate) static Const: OnceLock<String> = OnceLock::new();

use std::sync::OnceLock;
