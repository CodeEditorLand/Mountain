//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Shutdown_All::Fn: Shutdown_All
//!

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

/// `localPty:shutdownAll`: dispose every active terminal.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	use Common::Terminal::Provider::Trait as _;

	let IDs:Vec<u64> = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.GetAll()
		.into_values()
		.map(|State| State.Identifier)
		.collect();

	for ID in IDs {
		let _ = RunTime.Environment.DisposeTerminal(ID).await;
	}

	Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::Struct::New("Terminal:PTYMisc"))
}
