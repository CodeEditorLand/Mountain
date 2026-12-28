//! # LibraryMountain::IPC::ReactorSchema::Facts: embedded Rest fact documents
//!
//! ## Contract
//!
//! - `VSCodeAPI` and `VSCodeDTS` MUST be the generated Rest fact files embedded
//!   verbatim at compile time; nothing is copied by hand.
//! - `Text` MUST return the string field named by `Field`, or the empty string
//!   when the field is absent or not a string.
//! - `Rows` MUST parse a JSON array of rows and yield an empty list when the
//!   document is malformed.
//!
//! ## Limits
//!
//! - The documents are read-only static data compiled into the binary; editing
//!   the generated files changes the next build only.
//! - Effect claims are not embedded: the drift test reads the typed
//!   `Store::Upstream::EffectClaim` rows from `Target/Knowledge.redb`.

/// Generated Rest fact: declared `vscode.d.ts` API signatures.
pub const VSCodeAPI:&str =
	include_str!("../../../../../Rest/Generated/Fact/vscode-api.json");

/// Generated Rest fact: `vscode.d.ts` namespaces and surface pairs.
pub const VSCodeDTS:&str =
	include_str!("../../../../../Rest/Generated/Fact/vscode-dts.json");

/// Read one string field from a fact row, or the empty string when absent.
pub fn Text(Row:&serde_json::Value, Field:&str) -> String {
	Row.get(Field).and_then(serde_json::Value::as_str).unwrap_or("").to_string()
}

/// Parse an embedded JSON array of rows; malformed documents yield no rows.
pub fn Rows(Source:&str) -> Vec<serde_json::Value> {
	serde_json::from_str(Source).unwrap_or_default()
}
