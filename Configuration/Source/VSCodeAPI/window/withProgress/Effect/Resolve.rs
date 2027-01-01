//! # VSCodeAPI::window::withProgress::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let Options = match &Parsed {
		Value::Array(Items) => {
			Items.first().cloned().unwrap_or_else(|| json!({}))
		},

		Value::Object(Map) => {
			M!(Map |> Key("options") |> Clone).unwrap_or_else(|| json!({}))
		},

		_ => json!({}),
	};

	Ok(json!({
		"cancellable":M!(Flagged(Options, "cancellable", false)),
		"location":M!(Options |> Key("location") |> Clone |> Or(json!("notification"))),
		"provider":PROVIDER,
		"title":M!(Owned(Options, "title", "")),
	})
	.to_string())
}

use serde_json::{Value, json};

use super::super::Contract::PROVIDER::Const as PROVIDER;
