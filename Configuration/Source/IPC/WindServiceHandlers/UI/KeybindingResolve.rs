//! # LibraryMountain::IPC::WindServiceHandlers::UI::KeybindingResolve: resolve the best keybinding rule
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `keybinding:resolve`; fetches the provider's resolved rules, keeps rules
//!   whose normalised `key` equals argument 0 and whose `when` clause passes
//!   for argument 1 (context object, default `{}`), ranks them by source weight
//!   then when-clause specificity, and returns the winning rule or `null`.
//! - `MUST` rank sources user (3) > dynamic (2) > extension (1) > other (0)
//!   (mechanism: `SourceWeight` `match`).
//! - `MUST` drop a rule whose when clause fails to parse (mechanism:
//!   `deserialize::EvaluateClause` answers `false`).
//! - Refuses a missing or non-string key expression by returning
//!   `"keybinding:resolve requires a key expression"` (mechanism:
//!   `M!`/`Require`).
//! - Refuses a provider failure by returning the provider error string
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - A rule with no `when` clause passes with specificity 0.
//! - Rules tied on source weight and specificity resolve to the last one in the
//!   provider's order (mechanism: `Iterator::max_by_key`).
//! - Compares only `key` and `when`; `args` and other rule fields do not affect
//!   the match.
//! - Nothing bound yields `null`.
//!
//! Implementation detail: `SourceWeight` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Keybinding,
	Keybinding::Trait as _,
};
use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
};

/// Ranks a resolved rule by its `source` tag: user 3, dynamic 2, extension 1,
/// other 0.
fn SourceWeight(Rule:&Value) -> u32 {
	match M!(Rule |> Key("source") |> Texted) {
		Some("user") => 3,

		Some(Source) if Source.starts_with("dynamic") => 2,

		Some(Source) if Source.starts_with("extension") => 1,

		_ => 0,
	}
}

/// Resolves the highest-ranked keybinding rule for a key expression and
/// context snapshot, or `null` when none matches.
///
/// # Errors
///
/// Returns `keybinding:resolve requires a key expression` when argument 0 is
/// missing or not a string, and the provider error string when the resolved
/// rules cannot be fetched.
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

	let NormalizedInput = deserialize::NormalizeKeyExpression(KeyExpression);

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
							deserialize::NormalizeKeyExpression(Key)

								== NormalizedInput
						})
						.unwrap_or(false)
				})

				// Parse the `when` clause once per rule; the parsed
				// expression feeds both evaluation and specificity.
				.filter_map(|Rule| {
					let Clause = Rule.get("when").and_then(|V| V.as_str());

					let Expression =
						Clause.and_then(|Clause| deserialize::Parse(Clause).ok());

					let Pass = match &Expression {
						Some(Expression) => {
							deserialize::Evaluate(Expression, &Context)
						},

						None => deserialize::EvaluateClause(Clause, &Context),
					};

					match Pass {
						true => {
							let Specificity = Expression
								.as_ref()
								.map(deserialize::SpecificityOf)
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
