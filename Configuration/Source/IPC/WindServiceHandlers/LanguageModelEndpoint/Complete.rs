//! # LibraryMountain::IPC::WindServiceHandlers::LanguageModelEndpoint::Complete: `languageModelEndpoint:complete`
//!
//! ## Contract
//!
//! - `Fn(&[Value]) -> Result<Value, String>`: reads the `{ model, messages,
//!   maxTokens? }` payload through the shared
//!   `Common::Contract::Chat::ModelEndpoint::Request::ModelEndpointRequest`
//!   contract, refuses an unconfigured endpoint with the typed reason, and
//!   POSTs the OpenAI-compatible body to the endpoint's `chat/completions` URL
//!   over the shared outbound client
//!   (`ExtensionManagement::Gallery::Transport::Client`), with
//!   `Authorization: Bearer` only when the endpoint carries a key.
//! - Answers the parsed response JSON (`content`, `finishReason`, `usage`) from
//!   `Common::Contract::Chat::ModelEndpoint::Response::ModelEndpointResponse::JSON`.
//! - `MUST NOT` stream, retry or silently answer an empty success: every
//!   failure is an `Err` naming the step (unconfigured endpoint, invalid
//!   request, transport failure, non-success HTTP status or a body that is not
//!   an OpenAI-compatible chat-completions response).
//!
//! ## Limits
//!
//! - One-shot non-streaming completion with a 120 s request timeout; the
//!   caller owns cancellation.
//! - Does not log or echo the API key; a failure body is clipped to 300
//!   characters.

/// Sends one OpenAI-compatible chat-completions request to the configured
/// endpoint and answers the parsed response JSON.
pub async fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let Some(Endpoint) = super::Endpoint::Configured() else {
		return Err(super::Endpoint::Reason());
	};

	let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

	let Request = ModelEndpointRequest::Parse(&Payload)?;

	let Client = crate::ExtensionManagement::Gallery::Transport::Client::Fn()?;

	let mut Builder = Client
		.request(reqwest::Method::POST, Endpoint.CompletionsURL())
		.header(reqwest::header::CONTENT_TYPE, "application/json")
		.header(reqwest::header::ACCEPT, "application/json")
		.timeout(std::time::Duration::from_secs(120))
		.body(Request.Body().to_string());

	if let Some(Key) = &Endpoint.APIKey {
		Builder = Builder.header(reqwest::header::AUTHORIZATION, format!("Bearer {Key}"));
	}

	let Response = Builder
		.send()
		.await
		.map_err(|Error| format!("model endpoint request failed: {Error}"))?;

	let Status = Response.status();

	let Text = Response
		.text()
		.await
		.map_err(|Error| format!("model endpoint response read failed: {Error}"))?;

	if !Status.is_success() {
		let Clipped:String = Text.chars().take(300).collect();

		return Err(format!(
			"model endpoint answered {}: {Clipped}",

			Status.as_u16()
		));
	}

	let Body:Value = serde_json::from_str(&Text)
		.map_err(|Error| format!("model endpoint response is not JSON: {Error}"))?;

	let Parsed = ModelEndpointResponse::Parse(&Body)?;

	Ok(Parsed.JSON())
}

use Common::Contract::Chat::ModelEndpoint::Request::ModelEndpointRequest;

use Common::Contract::Chat::ModelEndpoint::Response::ModelEndpointResponse;

use serde_json::Value;
