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

	// Retain provider-scoped SCM UI commands so `sky:replay-events` can
	// rebuild the SCM viewlet in a freshly loaded renderer. The main-thread
	// `$scm:registerGroups` / `$scm:spliceResourceStates` RPCs only emit this
	// command; they never populate the legacy group/resource marker maps, so
	// without this retention a reload leaves the SCM view with no groups or
	// resource rows.
	if let Some(SCMHandle) = ProviderHandleOf(Operation, &Payload) {
		super::super::Replay::Record(SCMHandle, &Payload).await;
	}

	// Same channel request and failure fallback as `SkyRequest`; keep the
	// `op` tagging here so every command arm shares one wire path.
	super::SkyRequest::Fn(Environment, "sky://scm/command", Payload).await
}

use serde_json::{Value, json};

/// Returns the provider handle when `Operation` is a provider-scoped SCM UI
/// command, or `None` for quick-diff/diff/transient commands.
fn ProviderHandleOf(Operation:&str, Payload:&Value) -> Option<u32> {
	let Field = match Operation {
		"registerGroups"
		| "spliceResourceStates"
		| "updateGroup"
		| "updateGroupLabel"
		| "unregisterGroup" => "scmHandle",

		"updateSourceControl"
		| "setInputBoxValue"
		| "setInputBoxPlaceholder"
		| "setInputBoxEnablement"
		| "setInputBoxVisibility" => "handle",

		_ => return None,
	};

	Payload
		.get(Field)
		.and_then(Value::as_u64)
		.and_then(|Handle| u32::try_from(Handle).ok())
}
