//! # LibraryMountain::RPC::CocoonService::Provider::ProvideInlineCompletionItems: inline completions
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(&CocoonServiceImpl, ProvideInlineCompletionRequest) ->
//!   Result<Response<ProvideInlineCompletionResponse>, Status>`: runs
//!   `ProvideInlineCompletionItems` with `uri`, `position` and `{ triggerKind,
//!   selectedCompletionInfo }`, then maps `{ items }` or a top-level array into
//!   `InlineCompletionItem`s using `insertText` or `text`, `isSnippet`, and
//!   `command`.
//! - `MUST` skip entries whose text is empty.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//!
//! ## Limits
//!
//! - Cancellation and `Ok(None)` return the default empty response.
//! - Provider errors are logged and turned into the default empty response, not
//!   a `Status`.
//! - `range` is always `None`.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::{DTO::Position, Registry::Trait as _};
use serde_json::json;
use Vine::Generated::{
	InlineCompletionItem,
	ProvideInlineCompletionRequest,
	ProvideInlineCompletionResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests inline completions and maps the returned items.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI; provider errors
/// are logged and returned as an empty response.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideInlineCompletionRequest,
) -> Result<Response<ProvideInlineCompletionResponse>, Status> {
	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let Position_ = Request.position.as_ref();

	let Line = Position_.map(|P| P.line).unwrap_or(0);

	let Character = Position_.map(|P| P.character).unwrap_or(0);

	dev_log!(
		"provider",
		"ProvideInlineCompletionItems handle={} uri={} line={} char={}",
		Request.provider_handle,
		URI,
		Line,
		Character
	);

	let Forward = Service.Environment.ProvideInlineCompletionItems(
		Url::parse(URI).map_err(|E| {
			Status::invalid_argument(format!("Invalid URI: {}", E))
		})?,
		Position::Struct { Column:Character, LineNumber:Line },
		json!({
			"selectedCompletionInfo": Request.context.as_ref()
				.map(|C| C.selected_completion_info.as_str())
				.unwrap_or(""),
			"triggerKind": Request.context.as_ref().map(|C| C.trigger_kind).unwrap_or(0),
		}),
	);

	let Outcome = match Service
		.RunCancellable("ProvideInlineCompletionItems", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideInlineCompletionResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(Some(Raw)) => {
			// Raw is a JSON Value returned by Cocoon's provider.
			// Shape: { items: [{ insertText, range?, isSnippet?, command? }] }
			// or an array directly.
			let ItemsArr = M!(Raw
				|> Key("items")
				|> Listed
				|> Map(|V| V.clone())
				|> Or_Else(|| M!(Raw |> Arrayed |> Map(|V| V.clone())))
				|> Default);

			Ok(Response::new(ProvideInlineCompletionResponse {
				items:{
					let Eliminated:Vec<InlineCompletionItem> = ItemsArr
						.iter()
						.filter_map(|Item| {
							let InsertText =
								M!(Alias_Text(Item, "insertText", "text", ""));

							match InsertText.is_empty() {
								true => return None,
								false => {},
							}

							let IsSnippet = M!(Item |> Key("isSnippet") |> Flagged |> Or(false));

							// prost generates snake_case field names from proto
							// PascalCase.
							Some(InlineCompletionItem {
								command:M!(Item
						|> Key("command")
						|> Child("command")
						|> Texted
						|> Or_Else(|| M!(Item |> Key("command") |> Texted))
						|> Default)
								.to_string(),
								insert_text:InsertText.to_string(), /* Range is not
								                                     * hydrated here */
								is_snippet:IsSnippet,
								range:None,
							})
						})
						.collect();

					Eliminated
				},
			}))
		},

		Ok(None) => {
			Ok(Response::new(ProvideInlineCompletionResponse::default()))
		},

		Err(Error) => {
			dev_log!(
				"provider",
				"warn: [ProvideInlineCompletionItems] provider error: {}",
				Error
			);

			Ok(Response::new(ProvideInlineCompletionResponse::default()))
		},
	}
}
