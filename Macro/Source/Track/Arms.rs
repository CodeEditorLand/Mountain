//! # Track::Arms: the operations a handler implements
//!
//! ## What this is
//!
//! Every string literal in the pattern position of the outer
//! `match MethodName` inside a domain's `CreateEffect`.
//!
//! ## Why it exists
//!
//! The arm list is the implemented set. Comparing it with the predicate's
//! claims is the whole point of the derivation, so it has to be read from
//! syntax - not from a comment, and not from a list someone typed beside the
//! match.
//!
//! ## What it refuses
//!
//! - An inner match: only the outer `match MethodName` is read.
//! - A wildcard as an operation: `_` contributes nothing.

/// The operations one `CreateEffect` body implements.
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

	let Function = match super::Function::Fn(Source, "CreateEffect") {
		Some(Each) => Each,

		None => {
			return Err("no `CreateEffect` function".to_string());
		},
	};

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
