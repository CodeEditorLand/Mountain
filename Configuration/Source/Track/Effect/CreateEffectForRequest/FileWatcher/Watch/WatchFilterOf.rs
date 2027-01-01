//! # CreateEffectForRequest::FileWatcher::Watch::WatchFilterOf: watch ignore-flag reader

/// Reads per-kind ignore flags from a watch options object. Accepts the
/// ext-host camelCase flags and the correlated `filter` bitmask
/// (`FileChangeFilter`: UPDATED=2, ADDED=4, DELETED=8). Absent flags mean
/// "honor every kind".
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	Options: &Value,
) -> WatchFilter {
	let mut Filter = WatchFilter::default();

	let Some(Map) = Options.as_object() else {
		return Filter;
	};

	if Map.get("ignoreCreateEvents").and_then(Value::as_bool).unwrap_or(false) {
		Filter.IgnoreCreate = true;
	}

	if Map.get("ignoreChangeEvents").and_then(Value::as_bool).unwrap_or(false) {
		Filter.IgnoreChange = true;
	}

	if Map.get("ignoreDeleteEvents").and_then(Value::as_bool).unwrap_or(false) {
		Filter.IgnoreDelete = true;
	}

	if let Some(Mask) = Map.get("filter").and_then(Value::as_u64) {
		Filter.IgnoreChange = Filter.IgnoreChange || (Mask & 2) == 0;

		Filter.IgnoreCreate = Filter.IgnoreCreate || (Mask & 4) == 0;

		Filter.IgnoreDelete = Filter.IgnoreDelete || (Mask & 8) == 0;
	}

	Filter
}

use serde_json::Value;

use crate::Environment::Workspace::FileWatcherProvider::State::Filters::WatchFilter::FiltersWatchFilter as WatchFilter;
