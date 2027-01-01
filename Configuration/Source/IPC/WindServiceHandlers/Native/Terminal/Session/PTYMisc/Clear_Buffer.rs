//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Clear_Buffer::Fn: Clear_Buffer

/// `localPty:clearBuffer(id)`: drop the recent-output replay buffer for `id`.
#[cfg(not(feature = "ReactorTerminal"))]
pub fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	let ID = super::ID_From_Args::Fn(Arguments);

	if ID > 0 {
		crate::Environment::Runtime::TerminalProvider::Output::RemoveTerminalOutputBuffer::Fn(ID);
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:PTYMisc",
		),
	)
}

/// `ReactorTerminal` mode: clear the terminal's replay ring on its shard while
/// preserving its started flag (so output after `clearBuffer` still emits
/// live), and wait for the send before acknowledging so a clear-buffer followed
/// by a replay cannot observe the cleared bytes.
#[cfg(feature = "ReactorTerminal")]
pub async fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	let ID = super::ID_From_Args::Fn(Arguments);

	if ID > 0 {
		crate::Environment::Runtime::TerminalProvider::Output::RemoveTerminalOutputBuffer::Fn(ID).await;
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:PTYMisc",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
