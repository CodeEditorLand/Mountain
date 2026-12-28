//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Matcher: resolved problem matcher
//!
//! ## Contract
//!
//! - `Struct`: a resolved matcher definition (`owner`, `name`, `source`,
//!   default `severity`, compiled `patterns` and optional background/watching
//!   monitor).
//! - `Resolve(&Value, &str) -> Option<Struct>`: accepts a named matcher string
//!   (`$tsc`/`tsc`), an inline object with `pattern`, or an inline object with
//!   `base` that inherits a named matcher and optionally overrides `owner`,
//!   `name`, `source`, `severity` and `pattern`.
//! - `ResolveWith(&Value, &str, &Contributions::Struct) -> Option<Struct>`: the
//!   same resolution with extension-contributed named matchers and patterns
//!   available; `Resolve` is `ResolveWith` over an empty contribution table.
//! - `ToJSON(&self) -> Value`: `{ applyTo, owner, name, source, severity,
//!   fileLocation, patterns, background }` stored as the resolved definition
//!   (`background` is `null` for a matcher without a watching monitor).
//! - `FileLocation` and `ApplyTo` parse the matcher's `fileLocation` and
//!   `applyTo` settings (defaults `autoDetect` and `allDocuments`) and inherit
//!   them from `base` when the inline object defines neither.
//!
//! ## Limits
//!
//! - Unknown named matchers/patterns, invalid regexps and a missing `pattern`
//!   return `None` (skipped with a warning by `ResolveAll`).
//! - Base chains are bounded to eight levels.
//! - An unrecognized `fileLocation`/`applyTo` text falls back to the inherited
//!   value or the default instead of rejecting the matcher. `background`/
//!   `watching` monitors are inherited from `base` when the inline object
//!   defines none.

/// A resolved problem matcher definition.
#[derive(Clone)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)

struct Struct
{

	/// Diagnostics owner (matcher `owner`, fallback to the task source).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Owner:
		String,

	/// Matcher name (matcher `name`, fallback to the owner).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Name:
		String,

	/// Optional diagnostic source label (`source`).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Source:
		Option<String>,

	/// Default severity when a pattern captures no severity.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Severity:
		super::Severity::Enum,

	/// Compiled pattern sequence (one entry for single-line matchers).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Patterns:
		Vec<super::Pattern::Struct>,

	/// Optional background/watching phase monitor.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Watching:
		Option<super::Watching::Struct>,

	/// Captured file path resolution mode (`fileLocation`).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) FileLocation:
		super::FileLocation::Enum,

	/// Marker publication scope (`applyTo`).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) ApplyTo:
		super::ApplyTo::Enum,
}

impl Struct {

	/// Resolves one declared matcher definition.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Resolve(
		Value:&Value,

		FallbackOwner:&str,
	) -> Option<Self> {
		Self::ResolveWith(
			Value,

			FallbackOwner,

			&super::Contributions::Struct::default(),
		)
	}

	/// Resolves one declared matcher definition against the built-in table
	/// plus extension contributions.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn ResolveWith(
		Value:&Value,

		FallbackOwner:&str,

		Contributions:&super::Contributions::Struct,
	) -> Option<Self> {
		Self::ResolveDepth(Value, FallbackOwner, 0, Contributions)
	}

	fn ResolveDepth(
		Value:&Value,

		FallbackOwner:&str,

		Depth:usize,

		Contributions:&super::Contributions::Struct,
	) -> Option<Self> {
		if Depth > 8 {
			return None;
		}

		match Value {
			Value::String(Name) => {
				let Definition = Contributions
					.NamedMatcher(Name)
					.or_else(|| super::Builtins::NamedMatcher::Fn(Name))?;

				Self::ResolveDepth(
					&Definition,

					FallbackOwner,

					Depth + 1,

					Contributions,
				)
			},

			Value::Object(Map) => {
				let Base = Map
					.get("base")
					.and_then(Value::as_str)
					.and_then(|Name| {
						Contributions
							.NamedMatcher(Name)
							.or_else(|| super::Builtins::NamedMatcher::Fn(Name))
					})
					.and_then(|Definition| {
						Self::ResolveDepth(
							&Definition,

							FallbackOwner,

							Depth + 1,

							Contributions,
						)
					});

				let Patterns = if let Some(PatternValue) = Map.get("pattern") {
					Self::CompilePatterns(PatternValue, Contributions)?
				} else {
					Base.as_ref()?.Patterns.clone()
				};

				let Owner = Map
					.get("owner")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string)
					.or_else(|| Base.as_ref().map(|Base| Base.Owner.clone()))
					.unwrap_or_else(|| {
						let Trimmed = FallbackOwner.trim();

						if Trimmed.is_empty() {
							"task".to_string()
						} else {
							Trimmed.to_string()
						}
					});

				let Name = Map
					.get("name")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string)
					.or_else(|| Base.as_ref().map(|Base| Base.Name.clone()))
					.unwrap_or_else(|| Owner.clone());

				let Source = Map
					.get("source")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string)
					.or_else(|| {
						Base.as_ref().and_then(|Base| Base.Source.clone())
					});

				let Severity = Map
					.get("severity")
					.and_then(Value::as_str)
					.and_then(super::Severity::Enum::FromText)
					.or_else(|| Base.as_ref().map(|Base| Base.Severity))
					.unwrap_or(super::Severity::Enum::Error);

				let Watching = super::Watching::Struct::FromMatcher(Map)
					.or_else(|| {
						Base.as_ref().and_then(|Base| Base.Watching.clone())
					});

				let FileLocation = Map
					.get("fileLocation")
					.and_then(Value::as_str)
					.and_then(super::FileLocation::Enum::FromText)
					.or_else(|| Base.as_ref().map(|Base| Base.FileLocation))
					.unwrap_or_default();

				let ApplyTo = Map
					.get("applyTo")
					.and_then(Value::as_str)
					.and_then(super::ApplyTo::Enum::FromText)
					.or_else(|| Base.as_ref().map(|Base| Base.ApplyTo))
					.unwrap_or_default();

				if Patterns.is_empty() {
					return None;
				}

				Some(Self {
					ApplyTo,
					FileLocation,
					Name,
					Owner,
					Patterns,
					Severity,
					Source,
					Watching,
				})
			},

			_ => None,
		}
	}

	/// Compiles the `pattern` field: a named pattern string, one inline
	/// object, or an array of inline pattern objects.
	fn CompilePatterns(
		Value:&Value,

		Contributions:&super::Contributions::Struct,
	) -> Option<Vec<super::Pattern::Struct>> {
		match Value {
			Value::String(Name) => {
				match Contributions
					.NamedPattern(Name)
					.or_else(|| super::Builtins::NamedPattern::Fn(Name))?
				{
					Value::Array(Entries) => {
						let Compiled:Vec<super::Pattern::Struct> = Entries
							.iter()
							.filter_map(|Entry| {
								super::Pattern::Struct::Compile(Entry, false)
							})
							.collect();

						if Compiled.len() == Entries.len()

							&& !Compiled.is_empty()

						{
							Some(Compiled)
						} else {
							None
						}
					},

					Other => {
						super::Pattern::Struct::Compile(&Other, true)
							.map(|Pattern| vec![Pattern])
					},
				}
			},

			Value::Array(Entries) => {
				let Compiled:Vec<super::Pattern::Struct> = Entries
					.iter()
					.filter_map(|Entry| {
						super::Pattern::Struct::Compile(Entry, false)
					})
					.collect();

				if Compiled.len() == Entries.len() && !Compiled.is_empty() {
					Some(Compiled)
				} else {
					None
				}
			},

			Value::Object(_) => {
				super::Pattern::Struct::Compile(Value, true)
					.map(|Pattern| vec![Pattern])
			},

			_ => None,
		}
	}

	/// Serializes the resolved matcher definition.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn ToJSON(
		&self,
	) -> Value {
		json!({
			"applyTo": self.ApplyTo.AsText(),
			"background": self.Watching.as_ref().map(super::Watching::Struct::ToJSON),
			"fileLocation": self.FileLocation.AsText(),
			"name": self.Name,
			"owner": self.Owner,
			"patterns": self.Patterns.iter().map(super::Pattern::Struct::ToJSON).collect::<Vec<_>>(),
			"severity": self.Severity.AsText(),
			"source": self.Source,
		})
	}
}

use serde_json::{Value, json};
