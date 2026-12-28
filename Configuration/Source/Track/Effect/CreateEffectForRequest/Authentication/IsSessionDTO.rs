//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::IsSessionDTO: session DTO validator

/// Whether `Session` carries the fields `AuthenticationProvider::SessionsFor`
/// requires to deserialize an `AuthenticationSession` (so a partial event
/// payload can never poison the session registry).
pub(super) fn Fn(Session:&Value) -> bool {

	Session.get("id").and_then(Value::as_str).is_some()

		&& Session.get("accessToken").and_then(Value::as_str).is_some()

		&& Session
			.get("account")
			.and_then(|Account| Account.get("id"))
			.and_then(Value::as_str)
			.is_some()

		&& Session
			.get("account")
			.and_then(|Account| Account.get("label"))
			.and_then(Value::as_str)
			.is_some()

		&& Session
			.get("scopes")
			.and_then(Value::as_array)
			.map(|Items| Items.iter().all(Value::is_string))
			.unwrap_or(false)
}

use serde_json::Value;
