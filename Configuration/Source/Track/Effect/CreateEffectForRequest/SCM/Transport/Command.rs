//! # CreateEffectForRequest::SCM::Transport::Command: SCM Sky command helper

/// Sends one `sky://scm/command` UI request for an operation without a
/// dedicated channel.
pub(in super::super) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Operation:&str,

	Fields:Value,
) -> Value {

	let mut Payload = match Fields {
		Value::Object(Object) => Value::Object(Object),

		_ => json!({}),
	};

	if let Value::Object(Object) = &mut Payload {
		Object.insert("op".to_string(), json!(Operation));
	}

	// Same channel request and failure fallback as `SkyRequest`; keep the
	// `op` tagging here so every command arm shares one wire path.
	super::SkyRequest::Fn(Environment, "sky://scm/command", Payload).await
}

use serde_json::{Value, json};
