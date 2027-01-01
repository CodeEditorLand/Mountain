//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Base: base slot
//!
//! ## Contract
//!
//! - `Const` is the `OnceLock<String>` slot written by `Set::Fn` and read by
//!   `Get::Fn`.
//! - `MUST` keep the first write: a later `Set` is ignored (mechanism:
//!   `OnceLock::set`).
//!
//! ## Limits
//!
//! - Nothing at this level: one slot; `Get` computes its fallback without
//!   writing the slot.

/// The cached userdata base directory.
pub(crate) static Const: OnceLock<String> = OnceLock::new();

use std::sync::OnceLock;
