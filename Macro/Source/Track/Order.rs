//! # Track::Order: the `Try!` sequence, in source order
//!
//! ## What this is
//!
//! Every `Try!(Domain)` and `TryDeclining!(Domain)` invocation in the
//! dispatcher's `Fn`, in the order they appear.
//!
//! ## Why it exists
//!
//! Precedence is the first domain whose predicate accepts a method wins, so the
//! sequence is behaviour and not formatting. Reading it from the macro
//! invocations means a reordered chain is visible in the derived record without
//! anyone re-reading the file.
//!
//! ## What it refuses
//!
//! - An unnamed step: a `Try!` whose body is not one identifier is an error.
//! - An empty sequence: a dispatcher with no steps is not a dispatcher.

use super::Step;

/// The dispatcher's steps, in source order.
pub fn Fn(Source:&syn::File) -> Result<Vec<Step::Struct>, Vec<String>> {
	let Function = match super::Function::Fn(Source, "Fn") {
		Some(Each) => Each,

		None => {
			return Err(vec![
				"the dispatcher has no `Fn` function".to_string(),
			]);
		},
	};

	let mut Steps:Vec<Step::Struct> = Vec::new();

	for Each in &Function.block.stmts {
		let syn::Stmt::Macro(Value) = Each else {
			continue;
		};

		let Declining = match () {
			_ if Value.mac.path.is_ident("Try") => false,

			_ if Value.mac.path.is_ident("TryDeclining") => true,

			_ => continue,
		};

		match Value.mac.parse_body::<syn::Ident>() {
			Ok(Ident) => {
				Steps.push(Step::Struct { Name:Ident.to_string(), Declining });
			},

			Err(Each) => {
				return Err(vec![format!(
					"`{}` body: {Each}",
					if Declining { "TryDeclining!" } else { "Try!" }
				)]);
			},
		}
	}

	match Steps.is_empty() {
		true => Err(vec!["the dispatcher has no `Try!` sequence".to_string()]),

		false => Ok(Steps),
	}
}
