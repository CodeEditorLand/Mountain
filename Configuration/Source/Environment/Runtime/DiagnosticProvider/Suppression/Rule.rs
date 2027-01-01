//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::Suppression::Rule: one diagnostic suppression rule
//!
//! ## Contract
//!
//! - `SuppressionRuleRow`: one suppression rule matched against `(owner,
//!   resource URI, marker)`. Every configured field must match (logical AND):
//!   `owner` (exact owner string), `source` (exact `marker.source`), `code`
//!   (normalized diagnostic code, see `CodeOf`), `severity` (exact numeric
//!   marker severity: 8 Error, 4 Warning, 2 Information, 1 Hint), `resource`
//!   (exact URI, or a prefix match when the pattern ends with `*`) and `tag`
//!   (the marker carries the tag). An empty rule matches nothing, so a blank
//!   rule can never suppress every diagnostic.
//!
//! ## Limits
//!
//! - One leaf of `Suppression`; the parent module owns the rule matching and
//!   registry contract.

/// One suppression rule. Every configured field must match.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SuppressionRuleRow {
	/// Exact owner string to suppress (e.g. `"eslint"`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Owner: Option<String>,

	/// Exact `marker.source` to suppress (e.g. `"rustc"`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Source: Option<String>,

	/// Diagnostic code (string, number or `{ value }` object) to suppress.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Code: Option<Value>,

	/// Exact numeric marker severity to suppress (8/4/2/1).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Severity: Option<u32>,

	/// Exact resource URI, or a prefix when it ends with `*`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Resource: Option<String>,

	/// Marker tag that must be present.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Tag: Option<u32>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
