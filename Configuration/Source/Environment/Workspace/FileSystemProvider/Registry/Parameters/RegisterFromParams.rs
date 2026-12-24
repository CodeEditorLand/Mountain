//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Parameters::RegisterFromParams: leaf

/// Registers a provider from a legacy notification payload object.
///
/// # Errors
///
/// Returns `Err` when the payload lacks a valid `handle`/`scheme` or the
/// registry rejects the scheme.
pub fn Fn(Params:&Value) -> Result<Registration, String> {
	let Scheme = TextField(Params, "scheme")
		.or_else(|| TextField(Params, "Scheme"))
		.unwrap_or_default();

	let Handle = NumberAt(Params, "handle", 0).ok_or_else(|| {
		"register_file_system_provider: missing or invalid 'handle'".to_string()
	})?;

	let mut Capabilities =
		NumberAt(Params, "capabilities", 1).unwrap_or(CapabilityFileReadWrite);

	if Params.get("isReadonly").and_then(Value::as_bool).unwrap_or(false) {
		Capabilities |= CapabilityReadonly;
	}

	if Params.get("isCaseSensitive").and_then(Value::as_bool).unwrap_or(false) {
		Capabilities |= CapabilityPathCaseSensitive;
	}

	let ReadOnlyMessage = Params
		.get("readOnlyMessage")
		.or_else(|| Params.get("readonlyMessage"))
		.cloned();

	let SideCar = TextField(Params, "sidecar")
		.or_else(|| TextField(Params, "sidecarId"))
		.unwrap_or_else(|| DefaultSideCarIdentifier.to_string());

	let ExtensionIdentifier = Params
		.get("extensionId")
		.or_else(|| Params.get("extension_id"))
		.cloned();

	RegisterWithExtension(
		&Scheme,
		Handle,
		Capabilities,
		ReadOnlyMessage,
		&SideCar,
		ExtensionIdentifier,
	)
}

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::super::Constants::CapabilityFileReadWrite::Const as CapabilityFileReadWrite;
use super::super::Constants::CapabilityPathCaseSensitive::Const as CapabilityPathCaseSensitive;
use super::super::Constants::CapabilityReadonly::Const as CapabilityReadonly;
use super::super::Constants::DefaultSideCarIdentifier::Const as DefaultSideCarIdentifier;
use super::super::Types::Registration::Struct as Registration;
use super::super::Lookup::RegisterWithExtension::Fn as RegisterWithExtension;
use super::NumberAt::Fn as NumberAt;
use super::TextField::Fn as TextField;
