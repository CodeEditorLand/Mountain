//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Clear_Buffer::Fn: Clear_Buffer

/// `localPty:clearBuffer(id)`: drop the recent-output replay buffer for `id`.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let ID = super::ID_From_Args::Fn(Arguments);

	if ID > 0 {
		crate::Environment::Runtime::TerminalProvider::Output::RemoveTerminalOutputBuffer::Fn(ID);
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("Terminal:PTYMisc"),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
