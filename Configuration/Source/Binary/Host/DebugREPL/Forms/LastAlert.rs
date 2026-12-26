//! # LibraryMountain::Binary::Host::DebugREPL::Forms::LastAlert: most recent alert
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"alert":<record>}` for the newest ledger
//!   entry, or `ok {"alert":null}` when no alert has been requested yet.
//!
//! ## Limits
//!
//! - In-memory ledger only; at most 64 records are retained.

/// Answers the `last-alert` form.
pub fn Fn() -> String {

	Reply::Ok(json!({
		"alert": super::super::Alerts::Last().map(|Each| Each.Json()),
	}))
}

use serde_json::json;

use super::super::Reply;
