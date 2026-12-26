//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::Suppression: diagnostic suppression rules
//!
//! ## Contract
//!
//! - `Rule`: one suppression rule matched against `(owner, resource URI,
//!   marker)`. Every configured field must match (logical AND): `owner` (exact
//!   owner string), `source` (exact `marker.source`), `code` (normalized
//!   diagnostic code, see `CodeOf`), `severity` (exact numeric marker severity:
//!   8 Error, 4 Warning, 2 Information, 1 Hint), `resource` (exact URI, or a
//!   prefix match when the pattern ends with `*`) and `tag` (the marker carries
//!   the tag). An empty rule matches nothing, so a blank rule can never
//!   suppress every diagnostic.
//! - `RulesOf(&Value) -> Result<Vec<Rule>, Error_Common::Enum>`: resolves the
//!   `suppress` / `applySuppression` filter value: `true` uses the registered
//!   rules, `false`/`null` yields none, an object is one inline rule and an
//!   array is inline rules. Any other JSON shape is refused with
//!   `InvalidArgument`.
//! - `All` / `Replace` / `Add` / `Clear` / `Revision`: process-wide rule
//!   registry. `Revision` increments on every change so query caches keyed on
//!   the resolved rules cannot serve a stale suppressed view.
//! - `CodeOf(&Value) -> Option<String>`: normalizes a diagnostic code (string,
//!   number, or `{ value }` object) to the string used for matching.
//!
//! ## Limits
//!
//! - Suppression is a query-time view: `SetDiagnostics` still stores every
//!   marker and `sky://diagnostics/changed` still fans out every marker.
//! - No RPC/configuration route populates the registry yet; callers either pass
//!   inline `suppress` rules in the `GetAllDiagnostics` filter or call
//!   `Replace`/`Add` in-process.
//! - Rules match exact strings only (no regular expressions or globs beyond a
//!   trailing `*` on `resource`).

/// One suppression rule. Every configured field must match.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Rule {
	/// Exact owner string to suppress (e.g. `"eslint"`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Owner:Option<String>,

	/// Exact `marker.source` to suppress (e.g. `"rustc"`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Source:Option<String>,

	/// Diagnostic code (string, number or `{ value }` object) to suppress.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Code:Option<Value>,

	/// Exact numeric marker severity to suppress (8/4/2/1).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Severity:Option<u32>,

	/// Exact resource URI, or a prefix when it ends with `*`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Resource:Option<String>,

	/// Marker tag that must be present.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Tag:Option<u32>,
}

impl Rule {
	/// True when no field is configured; such a rule never suppresses.
	pub(crate) fn IsEmpty(&self) -> bool {
		self.Owner.is_none()
			&& self.Source.is_none()
			&& self.Code.is_none()
			&& self.Severity.is_none()
			&& self.Resource.is_none()
			&& self.Tag.is_none()
	}

	/// True when every configured field matches the given diagnostic.
	pub(crate) fn Matches(
		&self,

		Owner:&str,

		Resource:&str,

		Marker:&MarkerDataDTO,
	) -> bool {
		if self.IsEmpty() {
			return false;
		}

		if let Some(OwnerPattern) = &self.Owner {
			if OwnerPattern.as_str() != Owner {
				return false;
			}
		}

		if let Some(SourcePattern) = &self.Source {
			match Marker.Source.as_deref() {
				Some(Source) if Source == SourcePattern.as_str() => {},

				_ => return false,
			}
		}

		if let Some(CodePattern) = &self.Code {
			let Some(Wanted) = CodeOf(CodePattern) else {
				return false;
			};

			let Some(Actual) = Marker.Code.as_ref().and_then(CodeOf) else {
				return false;
			};

			if Wanted != Actual {
				return false;
			}
		}

		if let Some(SeverityPattern) = self.Severity {
			if Marker.Severity != SeverityPattern {
				return false;
			}
		}

		if let Some(ResourcePattern) = &self.Resource {
			if !ResourceMatches(ResourcePattern, Resource) {
				return false;
			}
		}

		if let Some(TagPattern) = self.Tag {
			let HasTag = Marker
				.Tags
				.as_ref()
				.map(|Tags| Tags.contains(&TagPattern))
				.unwrap_or(false);

			if !HasTag {
				return false;
			}
		}

		true
	}
}

/// Normalizes a diagnostic code (string, number or `{ value }` object) to the
/// string used for matching. Other shapes yield `None`.
pub(crate) fn CodeOf(Raw:&Value) -> Option<String> {
	match Raw {
		Value::String(Text) => Some(Text.clone()),

		Value::Number(Number) => Some(Number.to_string()),

		Value::Object(Map) => Map.get("value").and_then(CodeOf),

		_ => None,
	}
}

/// Matches a resource pattern: exact URI, or a prefix when it ends with `*`.
pub(crate) fn ResourceMatches(Pattern:&str, Resource:&str) -> bool {
	match Pattern.strip_suffix('*') {
		Some(Prefix) => Resource.starts_with(Prefix),

		None => Pattern == Resource,
	}
}

/// Resolves the `suppress` filter value into the rules to apply.
pub(crate) fn RulesOf(Raw:&Value) -> Result<Vec<Rule>, Error_Common::Enum> {
	match Raw {
		Value::Null => Ok(Vec::new()),

		Value::Bool(true) => Ok(All()),

		Value::Bool(false) => Ok(Vec::new()),

		Value::Object(_) => Ok(vec![ParseRule(Raw)?]),

		Value::Array(Items) => {
			let mut Rules = Vec::with_capacity(Items.len());

			for Item in Items {
				Rules.push(ParseRule(Item)?);
			}

			Ok(Rules)
		},

		Other => {
			Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"suppress".to_string(),

				Reason:format!(
					"Expected a boolean, a suppression rule object or an array of \
				 rules, got: {}",
					Other
				),
			})
		},
	}
}

fn ParseRule(Raw:&Value) -> Result<Rule, Error_Common::Enum> {
	serde_json::from_value::<Rule>(Raw.clone()).map_err(|Error| {
		Error_Common::Enum::InvalidArgument {
			ArgumentName:"suppress".to_string(),

			Reason:format!("Failed to parse suppression rule: {}", Error),
		}
	})
}

struct RegistryState {
	Rules:Vec<Rule>,

	Revision:u64,
}

fn Shared() -> &'static Mutex<RegistryState> {
	static Registry:OnceLock<Mutex<RegistryState>> = OnceLock::new();

	Registry.get_or_init(|| {
		Mutex::new(RegistryState { Rules:Vec::new(), Revision:0 })
	})
}

/// Returns a clone of every registered suppression rule.
pub(crate) fn All() -> Vec<Rule> {
	Shared()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner())
		.Rules
		.clone()
}

/// Monotonic revision of the registered rules; bumps on every change.
pub(crate) fn Revision() -> u64 {
	Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner()).Revision
}

/// Replaces the registered rules with `Rules` and returns the new count.
#[allow(dead_code)]
pub(crate) fn Replace(Rules:Vec<Rule>) -> usize {
	let mut Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.Rules = Rules;

	Guard.Revision = Guard.Revision.wrapping_add(1);

	Guard.Rules.len()
}

/// Appends one registered rule and returns the new count.
#[allow(dead_code)]
pub(crate) fn Add(Rule:Rule) -> usize {
	let mut Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.Rules.push(Rule);

	Guard.Revision = Guard.Revision.wrapping_add(1);

	Guard.Rules.len()
}

/// Removes every registered rule.
#[allow(dead_code)]
pub(crate) fn Clear() {
	let mut Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.Rules.clear();

	Guard.Revision = Guard.Revision.wrapping_add(1);
}

use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use Common::Error::Common as Error_Common;

use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
