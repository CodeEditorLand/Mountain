//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::TerminalProcessDataPayload: builds Cocoon's `$acceptTerminalProcessData` parameters (`[id, data]`)

/// Builds Cocoon's `$acceptTerminalProcessData` parameters (`[id, data]`).
///
/// `IPC::Provider::Trait::SendNotificationToSideCar` requires an owned
/// `serde_json::Value`, so this is the single owned copy of the chunk: the
/// `Cow` moves its buffer when it is already owned (lossy UTF-8) and allocates
/// once when it borrowed the chunk (valid UTF-8).
#[cfg(feature = "ReactorTerminalFanout")]
pub(crate) fn Fn(
	ID: u64,
	Data: std::borrow::Cow<'_, str>,
) -> Value {
	Value::Array(vec![Value::from(ID), Value::String(Data.into_owned())])
}

use serde_json::Value;
