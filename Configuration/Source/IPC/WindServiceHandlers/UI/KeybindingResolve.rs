//! # Mountain::IPC::WindServiceHandlers::UI::KeybindingResolve
//!
//! ## What this is
//!
//! Wire method `keybinding:resolve`: resolves the single best rule for a
//! pressed key against a context snapshot — merges all rule sources, filters by
//! normalised key expression and `when` evaluation, ranks by source weight
//! (user 3 > dynamic 2 > extension 1) then when-clause specificity;
//! `SourceWeight` and `WhenSpecificity` live here because `Fn` alone reads
//! them.
//!
//! ## What it refuses
//!
//! - Missing key expression: `"keybinding:resolve requires a key expression"`;
//!   nothing bound: `null`; provider errors propagate.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Keybinding,
	Keybinding::Trait as _,
};
use serde_json::{Value, json};

use crate::{
	Environment::Utility::WhenClause,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

fn SourceWeight(Rule:&Value) -> u32 {
	match M!(Rule |> Key("source") |> Texted) {
		Some("user") => 3,

		Some(Source) if Source.starts_with("dynamic") => 2,

		Some(Source) if Source.starts_with("extension") => 1,

		_ => 0,
	}
}

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let KeyExpression = M!(Arguments
		|> First
		|> Texted
		|> Require("keybinding:resolve requires a key expression"))?;

	let EmptyContext = json!({});

	let Context = M!(Arguments
		|> Key(1)
		|> Clone
		|> Filtered(|V| V.is_object())
		|> Or(EmptyContext));

	let NormalizedInput = WhenClause::NormalizeKeyExpression(KeyExpression);

	let Provider:Arc<dyn Keybinding::Trait> = RunTime.Environment.Require();

	let Rules = Provider
		.GetResolvedKeybinding()
		.await
		.map_err(|Error| Error.to_string())?;

	let Best = M!(Rules
		|> Arrayed
		|> Map(|All| {
			All.iter()
				.filter(|Rule| {
					Rule.get("key")
						.and_then(|V| V.as_str())
						.map(|Key| {
							WhenClause::NormalizeKeyExpression(Key)

								== NormalizedInput
						})
						.unwrap_or(false)
				})

				// Parse the `when` clause once per rule: the previous shape
				// parsed it for the filter and again for the specificity key.
				.filter_map(|Rule| {
					let Clause = Rule.get("when").and_then(|V| V.as_str());

					let Expression =
						Clause.and_then(|Clause| WhenClause::Parse(Clause).ok());

					let Pass = match &Expression {
						Some(Expression) => {
							WhenClause::Evaluate(Expression, &Context)
						},

						None => WhenClause::EvaluateClause(Clause, &Context),
					};

					match Pass {
						true => {
							let Specificity = Expression
								.as_ref()
								.map(WhenClause::SpecificityOf)
								.unwrap_or(0);

							Some((Rule, Specificity))
						},

						false => None,
					}
				})
				.max_by_key(|(Rule, Specificity)| {
					(SourceWeight(*Rule), *Specificity)
				})
				.map(|(Rule, _)| Rule)
				.cloned()
		})
		|> Default);

	Ok(Best.unwrap_or(Value::Null))
}
