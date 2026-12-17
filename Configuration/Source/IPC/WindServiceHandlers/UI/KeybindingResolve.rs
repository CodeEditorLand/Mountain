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

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Keybinding,
	Keybinding::Provider::Trait as _,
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

fn WhenSpecificity(Rule:&Value) -> u32 {
	M!(Rule |> Key("when") |> Texted)
		.and_then(|Clause| WhenClause::Parse(Clause).ok())
		.map(|Expression| WhenClause::SpecificityOf(&Expression))
		.unwrap_or(0)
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

	let Provider:Arc<dyn Keybinding::Provider::Trait> =
		RunTime.Environment.Require();

	let Rules = Provider
		.GetResolvedKeybinding()
		.await
		.map_err(|Error| Error.to_string())?;

	let Best = M!(Rules
		|> Arrayed
		|> Map(|All| {
			All.iter()
				.filter(|Rule| {
					M!(Rule
						|> Key("key")
						|> Texted
						|> Map(|Key| WhenClause::NormalizeKeyExpression(Key)
							== NormalizedInput)
						|> Default)
				})
				.filter(|Rule| {
					WhenClause::EvaluateClause(
						M!(Rule |> Key("when") |> Texted),

						&Context,
					)
				})
				.max_by_key(|Rule| (SourceWeight(Rule), WhenSpecificity(Rule)))
				.cloned()
		})
		|> Default);

	Ok(Best.unwrap_or(Value::Null))
}
