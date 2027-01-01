//! # LibraryMountain::Environment::Interface::StatusBarProvider::Tooltip: dynamic status-bar tooltip resolution
//!
//! ## Contract
//!
//! - `ProvideTooltipImpl(<Env>, <EntryID>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: reverse-calls Cocoon target `ExtHostStatusBar`,
//!   method `ProvideStatusbarTooltip`, with `[entry_identifier]` and a 5 s
//!   timeout, then parses the reply as `Option<Value>`.
//! - Refuses proxy failures with `Error_Common::Enum::IPCError`; a null or
//!   unparseable reply yields `Ok(None)` (mechanism: `unwrap_or(None)`).
//!
//! ## Limits
//!
//! - Does not check that the entry exists.
//! - Requires `Arc<ApplicationRunTime>` in Tauri state; its absence panics.

/// Resolves a dynamic tooltip for `entry_identifier` through Cocoon
/// reverse-RPC.
///
/// # Errors
///
/// Returns `IPCError` when the proxy call fails.
///
/// # Panics
///
/// Panics if `Arc<ApplicationRunTime>` is not managed in Tauri state.
pub(crate) async fn ProvideTooltipImpl(
	env:&MountainEnvironment,

	entry_identifier:String,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	dev_log!(
		"lifecycle",

		"[StatusBarProvider] Providing dynamic tooltip for entry: {}",

		entry_identifier
	);

	let run_time:Arc<ApplicationRunTime> = env
		.ApplicationHandle
		.state::<Arc<ApplicationRunTime>>()
		.inner()
		.clone();

	// This is a "reverse" call, where the host needs data from the sidecar.

	// If the response is null or fails to parse, we gracefully return None.
	Ok(serde_json::from_value(
		ProxyCocoon(
			&run_time,

			Target::Enum::ExtHostStatusBar,

			"ProvideStatusbarTooltip",

			json!([entry_identifier]),

			5000,
		)
		.await
		.map_err(|e| Error_Common::ErrorCommon::IPCError { Description:e })?,
	)
	.unwrap_or(None))
}

use std::sync::Arc;

use Common::{Error::Common as Error_Common, IPC::DTO::Target};

use tauri::Manager;

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
	dev_log,
};
