//! # Track::Declaration::Arms: the operations a handler implements

//! ## Contract
//!
//! - `Fn(Source, Registration) -> Result<Vec<String>, String>`: the operations
//!   one `CreateEffect::Fn` implements - the wire names of the registration
//!   leaf's `REGISTRATION` table when `Registration` is supplied (the
//!   `LanguageFeatures` domain), otherwise the string literals in the pattern
//!   position of the outer `match MethodName` of `CreateEffect::Fn`.
//! - `MUST` read the arms from parsed syntax (mechanism: `Patterns::Fn`); a
//!   wildcard contributes nothing.
//! - Refuses a module with neither a readable registration table nor a
//!   `CreateEffect::Fn` function by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A `CreateEffect::Fn` with no outer `match MethodName` yields an empty
//!   list, not an error.
//! - Reads the top-level statements of the body only; an inner match is never
//!   read.

/// The operations one domain leaf implements.
///
/// A domain whose registration leaf is supplied states its operations there;
/// otherwise they are the arm literals of its `CreateEffect::Fn`.
pub fn Fn(
	Source: &syn::File,

	Registration: Option<&syn::File>,
) -> Result<Vec<String>, String> {
	// A domain that declares the registration table states its operations
	// there. The absence of an outer match is then a different declaration,
	// not a missing implementation.
	if let Some(Registration) = Registration {
		match super::Table::Fn::Fn(Registration) {
			Ok(Rows) => {
				return Ok(Rows.into_iter().map(|Each| Each.Wire).collect());
			},

			Err(_) => {},
		}
	}

	let Function = M!(Take_Some_Or(
		crate::Track::Syntax::Function::Fn(Source, "Fn"),
		Each,
		{
			return Err("no `CreateEffect::Fn` function".to_string());
		}
	));

	match crate::Track::Syntax::Find::Fn::Fn(&Function.block.stmts) {
		Some(Value) => {
			let mut Operations: Vec<String> = Vec::new();

			for Arm in &Value.arms {
				Operations.extend(crate::Track::Syntax::Patterns::Fn(&Arm.pat));
			}

			Ok(Operations)
		},

		None => Ok(Vec::new()),
	}
}
