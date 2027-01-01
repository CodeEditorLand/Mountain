//! # Track::Syntax::Order::Fn: the dispatcher's steps, in source order.

/// The dispatcher's steps, in source order.
pub fn Fn(Source:&syn::File) -> Result<Vec<Step::ModelStepRow>, Vec<String>> {

	let Function = M!(Take_Some_Or(
		crate::Track::Syntax::Function::Fn(Source, "Fn"),

		Each,

		{
			return Err(vec![
				"the dispatcher has no `Fn` function".to_string(),
			]);
		}
	));

	let mut Steps:Vec<Step::ModelStepRow> = Vec::new();

	Collect(&Function.block.stmts, &mut Steps)?;

	match Steps.is_empty() {
		true => Err(vec!["the dispatcher has no `Try!` sequence".to_string()]),

		false => Ok(Steps),
	}
}

use crate::Track::Model::Step;

use super::Collect::Fn as Collect;
