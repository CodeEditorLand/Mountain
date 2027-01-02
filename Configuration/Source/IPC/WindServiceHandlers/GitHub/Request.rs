//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Request: `github:request`

/// Executes one GitHub API request message (`[envelope, bodyText]`) for a live
/// lease.
pub async fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	let Message = Arguments.first().ok_or_else(|| {
		String::from("github:request: missing request message")
	})?;

	let Envelope = Message.get(0).ok_or_else(|| {
		String::from("github:request: missing request envelope")
	})?;

	let ClientID = FieldText::Fn(Envelope, "clientId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| String::from("github:request: missing clientId"))?;

	let Target = FieldText::Fn(Envelope, "target").unwrap_or_default().to_string();

	let Payload = Envelope
		.get("request")
		.cloned()
		.ok_or_else(|| String::from("github:request: missing request"))?;

	let RequestID = FieldText::Fn(Envelope, "requestId").map(str::to_string);

	let BodyText = Message.get(1).and_then(Value::as_str);

	let PendingKey =
		RequestID.as_ref().map(|Each| format!("{ClientID}|{Each}"));

	let Flag = Arc::new(AtomicBool::new(false));

	if let Some(Key) = &PendingKey {
		let mut Guard = Locked::Fn();

		if Guard.Pending.contains_key(Key) {
			return Ok(RequestErrorResponse::Fn(
				"GitHub request is already in progress",
				"validation",
			));
		}

		Guard.Pending.insert(Key.clone(), Flag.clone());
	}

	let Outcome = Execute::Fn(&ClientID, &Target, &Payload, BodyText, &Flag).await;

	if let Some(Key) = &PendingKey {
		let mut Guard = Locked::Fn();

		if Guard
			.Pending
			.get(Key)
			.map(|Existing| Arc::ptr_eq(Existing, &Flag))
			.unwrap_or(false)
		{
			Guard.Pending.remove(Key);
		}
	}

	Ok(Outcome)
}

use std::sync::{
	Arc,
	atomic::AtomicBool,
};

use serde_json::Value;

use super::Service::{
	Argument::FieldText,
	Request::Execute,
	Response::RequestErrorResponse,
	Table::Locked,
};
