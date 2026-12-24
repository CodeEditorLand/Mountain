//! # CreateEffectForRequest::Configuration::Overrides::ScopeToLanguageOf: scope flag reader

use serde_json::Value;

/// Reads an optional boolean `scopeToLanguage` flag.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(Value:Option<&Value>) -> Option<bool> {
	Value.and_then(Value::as_bool)
}
