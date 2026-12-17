//! # Mountain::Environment::StatusBarProvider::Tooltip
//!
//! ## What this is
//!
//! Dynamic tooltip resolution for `MountainEnvironment`: reverse-calls Cocoon
//! `ExtHostStatusBar$ProvideStatusbarTooltip` via `proxy_cocoon` with a 5 s
//! timeout and parses the reply into `Option<Value>`.
//!
//! ## What it refuses
//!
//! - Proxy failures: `Common::Enum::IPCError`; null or unparseable replies:
//!   `None`.

use std::sync::Arc;

use CommonLibrary::{Error::Common, IPC::DTO::Target};
use tauri::Manager;
use serde_json::{Value, json};

use super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::proxy_cocoon,
	dev_log,
};

/// Tooltip resolution operations implementation for MountainEnvironment
pub(super) async fn provide_tooltip_impl(
	env:&MountainEnvironment,

	entry_identifier:String,
) -> Result<Option<Value>, Common::Enum> {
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
	let rpc_response = proxy_cocoon(
		&run_time,
		Target::Enum::ExtHostStatusBar,
		"ProvideStatusbarTooltip",
		json!([entry_identifier]),
		5000,
	)
	.await
	.map_err(|e| Common::Enum::IPCError { Description:e })?;

	// If the response is null or fails to parse, we gracefully return None.
	Ok(serde_json::from_value(rpc_response).unwrap_or(None))
}
