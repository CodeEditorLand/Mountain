//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Shutdown_All::Fn: Shutdown_All

/// `localPty:shutdownAll`: dispose every active terminal.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	let IDs: Vec<u64> = RunTime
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

	use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:PTYMisc",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
