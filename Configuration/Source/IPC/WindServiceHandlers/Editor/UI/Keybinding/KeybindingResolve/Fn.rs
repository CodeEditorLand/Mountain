//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingResolve::Fn::Fn: resolve the best keybinding rule

/// Resolves the highest-ranked keybinding rule for a key expression and
/// context snapshot, or `null` when none matches.
///
/// # Errors
///
/// Returns `keybinding:resolve requires a key expression` when argument 0 is
/// missing or not a string, and the provider error string when the resolved
/// rules cannot be fetched.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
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

	let NormalizedInput =
		deserialize::Key::NormalizeKeyExpression::Fn(KeyExpression);

	let Provider: Arc<dyn Keybinding::WorkbenchKeybinding> =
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
					Hosted::JSON::Field::Str::Fn(*Rule, "key")
						.map(|Key| {
							deserialize::Key::NormalizeKeyExpression::Fn(Key)

								== NormalizedInput
						})
						.unwrap_or(false)
				})

				// Parse the `when` clause once per rule; the parsed
				// expression feeds both evaluation and specificity.
				.filter_map(|Rule| {
					let Clause =
						Hosted::JSON::Field::Str::Fn(Rule, "when");

					let Expression =
						Clause.and_then(|Clause| deserialize::Parse::Fn(Clause).ok());

					let Pass = match &Expression {
						Some(Expression) => {
							deserialize::Evaluate::Fn(Expression, &Context)
						},

						None => deserialize::Evaluate::EvaluateClause::Fn(Clause, &Context),
					};

					match Pass {
						true => {
							let Specificity = Expression
								.as_ref()
								.map(deserialize::Key::SpecificityOf::Fn)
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

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
};
use serde_json::{Value, json};

use super::SourceWeight::Fn as SourceWeight;
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
};
