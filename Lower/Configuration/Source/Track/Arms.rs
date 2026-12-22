//! # Track::Arms: the operations a handler implements
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Vec<String>, String>`: the operations one
//!   `CreateEffect` implements - the wire names of the module's `REGISTRATION`
//!   table when it declares one, otherwise the string literals in the pattern
//!   position of the outer `match MethodName`.
//! - `MUST` read the arms from parsed syntax (mechanism: `Patterns::Fn`); a
//!   wildcard contributes nothing.
//! - Refuses a module with neither a registration table nor a `CreateEffect`
//!   function by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A `CreateEffect` with no outer `match MethodName` yields an empty list,
//!   not an error.
//! - Reads the top-level statements of the body only; an inner match is never
//!   read.

/// The operations one domain module implements.
///
/// A module that declares a registration table states them there; otherwise
/// they are the arm literals of its `CreateEffect`.
pub fn Fn(Source:&syn::File) -> Result<Vec<String>, String> {

	// A module that declares the registration table states its operations
	// there. The absence of an outer match is then a different declaration,
	// not a missing implementation.
	match super::Table::Fn(Source) {
		Ok(Rows) => {
			return Ok(Rows.into_iter().map(|Each| Each.Wire).collect());
		},

		Err(_) => {},
	}

	let Function =
		M!(Take_Some_Or(super::Function::Fn(Source, "CreateEffect"), Each, {
			return Err("no `CreateEffect` function".to_string());
		}));

	match super::Find::Fn(&Function.block.stmts) {
		Some(Value) => {
			let mut Operations:Vec<String> = Vec::new();

			for Arm in &Value.arms {
				Operations.extend(super::Patterns::Fn(&Arm.pat));
			}

			Ok(Operations)
		},

		None => Ok(Vec::new()),
	}
}
