//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::BreakpointDeltaRecord: builds a Sky/Cocoon-facing breakpoint record from a parsed entry, normalizing ids, types, URIs and line/column fields

/// Builds a Sky/Cocoon-facing breakpoint record from a parsed entry and its
/// raw payload: normalizes `id`, `type`/`kind`, `uri`, 0-based `line`/
/// `character` and 1-based `lineNumber`/`column` for source breakpoints and
/// preserves any extra fields (function name, data id, condition, ...).
pub(crate) fn Fn(Entry: &BreakpointEntry, Raw: &Value) -> Value {
	let mut Record = match Raw {
		Value::Object(Object) => Value::Object(Object.clone()),

		_ => json!({}),
	};

	let Declared = Entry.kind.to_lowercase();

	let Kind = if Declared == "function" || Declared == "data" {
		Declared
	} else if Raw.get("dataId").is_some() || Raw.get("src").is_some() {
		"data".to_string()
	} else if Raw.get("functionName").is_some()
		|| (Raw.get("name").is_some()
			&& Raw.get("uri").is_none()
			&& Raw.get("line").is_none()
			&& Raw.get("lineNumber").is_none()
			&& Entry.uri.is_empty())
	{
		"function".to_string()
	} else {
		"source".to_string()
	};

	Record["id"] = json!(Entry.id);

	Record["kind"] = json!(Kind.clone());

	Record["type"] = json!(Kind);

	Record["enabled"] = json!(Entry.enabled);

	if !Entry.uri.is_empty() {
		Record["uri"] = json!(Entry.uri);
	}

	if Kind == "source" {
		let RawStart = Raw
			.get("location")
			.and_then(|Location| Location.get("range"))
			.and_then(|Range| Range.get("start"));

		if let Some((Zero, One)) = match (
			Raw.get("line").and_then(Value::as_u64),
			Raw.get("lineNumber").and_then(Value::as_u64),
			RawStart
				.and_then(|Start| Start.get("line"))
				.and_then(Value::as_u64),
			Entry.line,
		) {
			(Some(Zero), ..) => Some((Zero, Zero + 1)),

			(_, Some(One), ..) => Some((One.saturating_sub(1), One)),

			(_, _, Some(Zero), _) => Some((Zero, Zero + 1)),

			(_, _, _, One) if One > 0 => Some((One - 1, One)),

			_ => None,
		} {
			Record["line"] = json!(Zero);

			Record["lineNumber"] = json!(One);
		}

		if let Some((Zero, One)) = match (
			Raw.get("character").and_then(Value::as_u64),
			Raw.get("column").and_then(Value::as_u64),
			RawStart
				.and_then(|Start| Start.get("character"))
				.and_then(Value::as_u64),
			Entry.column,
		) {
			(Some(Zero), ..) => Some((Zero, Zero + 1)),

			(_, Some(One), ..) => Some((One.saturating_sub(1), One)),

			(_, _, Some(Zero), _) => Some((Zero, Zero + 1)),

			(_, _, _, Some(One)) if One > 0 => Some((One - 1, One)),

			_ => None,
		} {
			Record["character"] = json!(Zero);

			Record["column"] = json!(One);
		}
	}

	Record
}

use std::sync::Arc;

use Common::{
	Debug,
	Debug::ContractDebug as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{
	ApplicationState::State::{
		ApplicationState::StateApplicationState as ApplicationState,
		FeatureState::Runtime::Debug::{
			BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
			DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
		},
	},
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
