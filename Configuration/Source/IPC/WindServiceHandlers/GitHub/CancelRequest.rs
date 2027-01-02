//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::CancelRequest: `github:cancelRequest`

/// Flags one pending GitHub request as cancelled (`github:cancelRequest`).
pub fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	let Object = Arguments
		.first()
		.ok_or_else(|| String::from("github:cancelRequest: missing request"))?;

	let ClientID = FieldText::Fn(Object, "clientId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			String::from("github:cancelRequest: missing clientId")
		})?;

	let RequestID = FieldText::Fn(Object, "requestId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			String::from("github:cancelRequest: missing requestId")
		})?;

	let mut Guard = Locked::Fn();

	if let Some(Flag) = Guard.Pending.remove(&format!("{ClientID}|{RequestID}"))
	{
		Flag.store(true, Ordering::Relaxed);
	}

	Ok(Value::Null)
}

use std::sync::atomic::Ordering;

use serde_json::Value;

use super::Service::{Argument::FieldText, Table::Locked};
