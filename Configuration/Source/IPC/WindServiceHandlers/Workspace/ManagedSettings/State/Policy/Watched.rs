//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::Watched: watched table cell
//!
//! ## Contract
//!
//! - `Const`: process-wide watched definition table, initialized on first
//!   access.
//!
//! ## Limits
//!
//! - Private to `State`; `Definitions::Fn` initializes it.

/// Process-wide watched definition table, initialized on first access.
pub(super) static Const: OnceLock<
	Mutex<BBTreeMap<String, Kind::PolicyKindEnum>>,
> = OnceLock::new();

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::BBTreeMap;

use super::Kind;
