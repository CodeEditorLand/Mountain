//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Argument::ClientIDOf: read the caller-generated `clientId` of request arguments

/// Reads the caller-generated `clientId` of request arguments.
pub(in crate::IPC::WindServiceHandlers::GitHub) fn Fn(Arguments: &[Value], Wire: &str) -> Result<String, String> {
	Arguments
		.first()
		.and_then(|Each| FieldText::Fn(Each, "clientId"))
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| format!("{Wire}: missing clientId"))
}

use serde_json::Value;

use super::FieldText;
