//! # LibraryMountain::IPC::WindServiceHandlers::LanguageModelEndpoint::Describe: `languageModelEndpoint:describe`

/// Answers the configured endpoint's model list, or the honest unconfigured
/// state; never a fabricated model.
pub fn Fn(_Arguments: &[Value]) -> Result<Value, String> {
	Ok(super::Endpoint::Describe())
}

use serde_json::Value;
