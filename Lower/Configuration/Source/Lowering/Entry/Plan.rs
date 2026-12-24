//! # Lowering::Entry::Plan: validate one plan and expand it.

use super::super::Contract::Schema::Const as SCHEMA;
use super::Expand::Fn as Expand;

/// Validate one plan and expand it.
///
/// The schema check lives here rather than in a build script so a test can
/// exercise it: a build script cannot be unit-tested, and a stale plan is the
/// most likely reason a consumer fails. The build script keeps only the parts
/// that are genuinely about building - where the plan is and where the output
/// goes - and this keeps the part that is a decision.
///
/// # Errors
///
/// Returns a message when `<Text>` is not valid JSON, declares a schema other
/// than `SCHEMA`, or fails to expand.
pub fn Fn(Text:&str) -> Result<String, String> {
	let Parsed:serde_json::Value = serde_json::from_str(Text)
		.map_err(|Each| format!("the projection is not valid JSON: {Each}"))?;

	let Declared = M!(Parsed |> Key("Schema") |> Texted |> Or(""));

	match Declared == SCHEMA {
		true => Expand(Text),

		false => {
			Err(format!(
				"the plan declares schema `{Declared}`, not `{SCHEMA}`: \
				 re-run `Maintain Derive` to regenerate it"
			))
		},
	}
}
