//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Contributions: extension-contributed named matchers and patterns
//!
//! ## Contract
//!
//! - `Struct`: the named `problemMatchers` and `problemPatterns` collected from
//!   extension manifests' `contributes` objects, keyed without the leading `$`.
//! - `FromContributes(&[Value]) -> Struct`: reads each `contributes` object's
//!   `problemMatchers` and `problemPatterns` arrays. Entries without a
//!   non-empty string `name` are skipped; a multi-line named pattern (`{ name,
//!   patterns: [...] }`) is normalised to its `patterns` array so the existing
//!   pattern compiler accepts it. Later contributions with the same name
//!   replace earlier ones, matching VS Code's registry order.
//! - `NamedMatcher(&str) -> Option<Value>` and `NamedPattern(&str) ->
//!   Option<Value>`: look up a contributed definition; the leading `$` is
//!   optional.
//!
//! ## Limits
//!
//! - Pure data: does not scan extension directories or read package.json; the
//!   caller passes the already-scanned `contributes` values.
//! - Only the `problemMatchers`/`problemPatterns` contribution points are read;
//!   other contribution data is ignored.
//! - Duplicate names are last-writer-wins in the order the caller passes the
//!   contributes objects.

/// Extension-contributed named problem matchers and patterns.
#[derive(Clone, Default)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)
struct Struct
{
	/// Named matcher definitions keyed without the leading `$`.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Matchers:
		BTreeMap<String, Value>,

	/// Named pattern definitions keyed without the leading `$`.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Patterns:
		BTreeMap<String, Value>,
}

impl Struct {
	/// Collects the named matchers and patterns from `contributes` objects.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn FromContributes(
		Contributions:&[Value],
	) -> Self {
		let mut Result = Self::default();

		for Contributes in Contributions {
			let Some(Map) = Contributes.as_object() else {
				continue;
			};

			if let Some(Entries) =
				Map.get("problemMatchers").and_then(Value::as_array)
			{
				for Entry in Entries {
					let Some(Name) = Entry.get("name").and_then(Value::as_str)
					else {
						continue;
					};

					let Key =
						Name.trim().strip_prefix('$').unwrap_or(Name.trim());

					if Key.is_empty() {
						continue;
					}

					Result.Matchers.insert(Key.to_string(), Entry.clone());
				}
			}

			if let Some(Entries) =
				Map.get("problemPatterns").and_then(Value::as_array)
			{
				for Entry in Entries {
					let Some(Name) = Entry.get("name").and_then(Value::as_str)
					else {
						continue;
					};

					let Key =
						Name.trim().strip_prefix('$').unwrap_or(Name.trim());

					if Key.is_empty() {
						continue;
					}

					// A multi-line named pattern is `{ name, patterns: [...]
					// }`; normalise it to the array the pattern compiler
					// accepts.
					let Normalized = match Entry.get("patterns") {
						Some(Value::Array(Patterns)) => {
							Value::Array(Patterns.clone())
						},

						_ => Entry.clone(),
					};

					Result.Patterns.insert(Key.to_string(), Normalized);
				}
			}
		}

		Result
	}

	/// Looks up a contributed named matcher; the leading `$` is optional.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn NamedMatcher(
		&self,

		Name:&str,
	) -> Option<Value> {
		let Key = Name.strip_prefix('$').unwrap_or(Name);

		self.Matchers.get(Key).cloned()
	}

	/// Looks up a contributed named pattern; the leading `$` is optional.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn NamedPattern(
		&self,

		Name:&str,
	) -> Option<Value> {
		let Key = Name.strip_prefix('$').unwrap_or(Name);

		self.Patterns.get(Key).cloned()
	}
}

use std::collections::BTreeMap;

use serde_json::Value;
