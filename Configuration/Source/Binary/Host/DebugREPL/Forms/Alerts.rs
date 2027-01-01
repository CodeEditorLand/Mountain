//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Alerts: list the alert ledger
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"count":N,"alerts":[<record>,...]}` with
//!   every record in the bounded ledger, oldest first.
//!
//! ## Limits
//!
//! - At most 64 records (the ledger drops the oldest); never contacts the
//!   dialog backend.

/// Answers the `alerts` form.
pub fn Fn() -> String {

	let Records = super::super::Alerts::List();

	Reply::Ok(json!({
		"alerts": Records.iter().map(|Each| Each.JSON()).collect::<Vec<_>>(),
		"count": Records.len(),
	}))
}

use serde_json::json;

use super::super::Reply;
