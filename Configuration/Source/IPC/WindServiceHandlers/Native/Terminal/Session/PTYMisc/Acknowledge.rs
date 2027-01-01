//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn: Acknowledge

/// `localPty:{setParentWindow,setNextCommandId,setUnicodeVersion,
/// requestDetachInstance,acceptDetachInstanceReply,getWslPath}`: no detached
/// pty host and no Windows WSL, so these acknowledge with `null`.
pub fn Fn() -> Result<Value, String> {
	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:PTYMisc",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
