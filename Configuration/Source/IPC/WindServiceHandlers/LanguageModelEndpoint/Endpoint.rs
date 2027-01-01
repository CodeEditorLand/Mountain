//! # LibraryMountain::IPC::WindServiceHandlers::LanguageModelEndpoint::Endpoint: resolves the configured out-of-box model endpoint
//!
//! ## Contract
//!
//! - `Resolved() -> Result<ModelEndpoint, String>`: reads the endpoint
//!   configuration through the host environment owner
//!   (`Hosted::Environment::Read`): `LandModelEndpointURL` and
//!   `LandModelEndpointModel` are required, `LandModelEndpointAPIKey`,
//!   `LandModelEndpointFamily`, `LandModelEndpointVersion`,
//!   `LandModelEndpointMaxInputTokens` and `LandModelEndpointMaxOutputTokens`
//!   are optional, and resolves the shared
//!   `Common::Contract::Chat::ModelEndpoint::Endpoint::ModelEndpoint::Resolve`
//!   contract. A missing required variable, an unparsable token bound or a
//!   refused value is an `Err` naming the typed reason.
//! - `Configured() -> Option<ModelEndpoint>`: the resolved endpoint, or `None`
//!   when it is unconfigured or invalid (the honest out-of-box state).
//! - `Reason() -> String`: the typed reason `Resolved` reported, empty when the
//!   endpoint is configured.
//! - `Describe() -> Value`: the `languageModelEndpoint:describe` answer `{
//!   configured, vendor, models }`, plus `reason` while unconfigured; `models`
//!   holds `Endpoint::Information` while configured and stays empty otherwise.
//!
//! ## Limits
//!
//! - No default endpoint, key or model ships: absent configuration is the
//!   honest unavailable state the stock workbench shows as no provider model.
//! - Does not call the endpoint: `Complete` owns the HTTP call.
//! - Never logs or echoes the API key.

/// Resolves the configured endpoint, or the typed reason it is unavailable.
pub fn Resolved() -> Result<ModelEndpoint, String> {
	let Where = Hosted::Environment::Read::String("LandModelEndpointURL")
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			String::from(
				"no model endpoint is configured (set LandModelEndpointURL and LandModelEndpointModel)",
			)
		})?;

	let Model = Hosted::Environment::Read::String("LandModelEndpointModel")
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			String::from(
				"no model endpoint model is configured (set LandModelEndpointURL and LandModelEndpointModel)",
			)
		})?;

	let APIKey = Hosted::Environment::Read::String("LandModelEndpointAPIKey");

	let Family = Hosted::Environment::Read::String("LandModelEndpointFamily");

	let Version = Hosted::Environment::Read::String("LandModelEndpointVersion");

	let MaxInputTokens =
		TokenBound("LandModelEndpointMaxInputTokens", DefaultMaxInputTokens)?;

	let MaxOutputTokens =
		TokenBound("LandModelEndpointMaxOutputTokens", DefaultMaxOutputTokens)?;

	ModelEndpoint::Resolve(
		&Where,
		&Model,
		APIKey.as_deref(),
		Family.as_deref(),
		Version.as_deref(),
		MaxInputTokens,
		MaxOutputTokens,
	)
}

/// The configured endpoint, or `None` when it is unconfigured or invalid.
pub fn Configured() -> Option<ModelEndpoint> { Resolved().ok() }

/// The typed reason the endpoint is unavailable; empty while it is configured.
pub fn Reason() -> String { Resolved().err().unwrap_or_default() }

/// The `languageModelEndpoint:describe` answer.
pub fn Describe() -> Value {
	match Resolved() {
		Ok(Endpoint) => {
			json!({
				"configured": true,
				"models": [Endpoint.Information()],
				"vendor": Vendor,
			})
		},

		Err(Reason) => {
			json!({
				"configured": false,
				"models": [],
				"reason": Reason,
				"vendor": Vendor,
			})
		},
	}
}

/// One optional positive token bound read from the host environment.
fn TokenBound(Name: &str, Default: u32) -> Result<u32, String> {
	match Hosted::Environment::Read::String(Name) {
		None => Ok(Default),

		Some(Text) => {
			match Text.trim() {
				"" => Ok(Default),

				Value => {
					match Value.parse::<u32>() {
						Ok(Parsed) if Parsed > 0 => Ok(Parsed),

						_ => Err(format!("{Name} must be a positive integer")),
					}
				},
			}
		},
	}
}

use Common::Contract::Chat::ModelEndpoint::Endpoint::{
	DefaultMaxInputTokens,
	DefaultMaxOutputTokens,
	ModelEndpoint,
	Vendor,
};
use serde_json::{Value, json};
