//! # Mountain::RPC::CocoonService::Provider::ProvideCodeActions
//!
//! ## What this is
//!
//! Forwards a code-actions request to the registered provider via the
//! cancellable `ProvideCodeActions` run with range and an empty-diagnostics
//! context; currently always returns an empty list pending action-DTO mapping.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Code actions failed: …"`.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideCodeActionsRequest,
	ProvideCodeActionsResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCodeActionsRequest,
) -> Result<Response<ProvideCodeActionsResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing code actions for provider {}",
		Request.provider_handle
	);

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let R = Request.range.as_ref();

	let Range = json!({
		"StartLineNumber": R.and_then(|R| R.start.as_ref()).map(|P| P.line).unwrap_or(0),
		"StartColumn": R.and_then(|R| R.start.as_ref()).map(|P| P.character).unwrap_or(0),
		"EndLineNumber": R.and_then(|R| R.end.as_ref()).map(|P| P.line).unwrap_or(0),
		"EndColumn": R.and_then(|R| R.end.as_ref()).map(|P| P.character).unwrap_or(0),
	});

	let ContextDTO = json!({ "diagnostics": [], "only": null });

	let Forward =
		Service.environment.ProvideCodeActions(DocumentURI, Range, ContextDTO);

	let Outcome =
		match Service.RunCancellable("ProvideCodeActions", Forward).await {
			Some(Outcome) => Outcome,

			None => {
				return Ok(Response::new(ProvideCodeActionsResponse {
					actions:Vec::new(),
				}));
			},
		};

	match Outcome {
		Ok(_) => {
			Ok(Response::new(ProvideCodeActionsResponse { actions:Vec::new() }))
		},

		Err(Error) => {
			Err(Status::internal(format!("Code actions failed: {}", Error)))
		},
	}
}
