//! # Track::Order: the `Try!` sequence, in source order
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Vec<Step::Struct>, Vec<String>>`: every `Try!` and
//!   `TryDeclining!` invocation in the dispatcher's `Fn`, in source order, with
//!   its decline flag.
//! - Refuses a macro body that is not a single identifier, a dispatcher with no
//!   `Fn`, and a dispatcher with no step, by returning `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads the top-level statements of `Fn` only; a step inside a nested block
//!   is not seen.
//! - Recognises a bare `Try!`/`TryDeclining!` path only; a qualified path is
//!   skipped.

use super::Step;

/// The dispatcher's steps, in source order.
pub fn Fn(Source:&syn::File) -> Result<Vec<Step::Struct>, Vec<String>> {

	let Function = M!(Take_Some_Or(super::Function::Fn(Source, "Fn"), Each, {
		return Err(vec!["the dispatcher has no `Fn` function".to_string()]);
	}));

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
				Steps.push(Step::Struct { Declining, Name:Ident.to_string() });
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
