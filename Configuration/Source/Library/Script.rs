//! # LibraryMountain::Script: compiled-script include macro and JSON binding
//!
//! ## Contract
//!
//! - `Script!` includes one compiled script from `OUT_DIR/<Path>.js`; the
//!   build's `Scripts` phase compiles every `.ts`/`.cts` under
//!   `Configuration/Source` with OXC.
//! - `Bind(<Source>, <Values>) -> Result<String, String>` delegates to the
//!   shared `Syntactic::TypeScript::Bind::Fn`: one OXC parse, identifier
//!   expressions replaced with parsed JavaScript literals, compact emission
//!   through `Syntactic::TypeScript::Emit::Program::Minified::Fn`. A script
//!   that does not parse, a binding that is not an object, or a value that is
//!   not serialisable is an error; placeholders are never patched as raw text,
//!   so occurrences inside strings or comments are left untouched.
//!
//! ## Limits
//!
//! - The binding rules live in `Syntactic::TypeScript::Bind`; this wrapper only
//!   keeps Mountain's historical module path and error strings. Only
//!   `Expression::Identifier` references are bound; property names, declaration
//!   ids and labels are not. Binding is all-or-nothing per call: every provided
//!   value is serialised even when the script never references it.

/// Include one compiled script from `OUT_DIR/<Path>.js`.
macro_rules! Script {
	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}

/// Bind JSON values into the placeholder identifiers of one compiled script.
pub fn Bind(Source:&str, Values:&serde_json::Value) -> Result<String, String> {
	Syntactic::TypeScript::Bind::Fn(Source, Values)
}
