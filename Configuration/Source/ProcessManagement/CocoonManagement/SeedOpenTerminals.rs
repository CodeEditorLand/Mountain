//! # Mountain::ProcessManagement::CocoonManagement::SeedOpenTerminals: seed open terminals
//!
//! ## Contract
//!
//! - `Fn(SideCarID: &str, Environment: &Arc<MountainEnvironment>)`: sends an
//!   `$acceptTerminalOpened` notification for each active terminal with `id`,
//!   `name` and `pid`.
//! - Refuses no active terminals by sending nothing (mechanism: empty guard);
//!   ignores per-terminal send failures (mechanism: `let _ =`).
//!
//! ## Limits
//!
//! - Does not report send failures or confirm receipt.
//! - Does not include terminal fields beyond `id`, `name` and `pid`.

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Seeds Cocoon's terminal state with terminals already running in the
/// workbench.
pub(crate) async fn Fn(SideCarID:&str, Environment:&Arc<MountainEnvironment>) {
	let ActiveTerminals =
		Environment.ApplicationState.Feature.Terminals.GetAll();

	if !ActiveTerminals.is_empty() {
		dev_log!(
			"terminal",
			"[CocoonManagement] Seeding {} open terminal(s) to Cocoon",
			ActiveTerminals.len()
		);

		for (ID, Terminal) in &ActiveTerminals {
			let Payload = serde_json::json!({
				"id": ID,
				"name": Terminal.Name,
				"pid": Terminal.OSProcessIdentifier,
			});

			let _ = crate::Vine::Client::SendNotification::Fn(
				SideCarID.to_string(),
				"$acceptTerminalOpened".to_string(),
				Payload,
			)
			.await;
		}
	}
}
