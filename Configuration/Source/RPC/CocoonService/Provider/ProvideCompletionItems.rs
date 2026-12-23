//! # LibraryMountain::RPC::CocoonService::Provider::ProvideCompletionItems: completion items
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
//! - `Fn(&CocoonServiceImpl, ProvideCompletionItemsRequest) ->
//!   Result<Response<ProvideCompletionItemsResponse>, Status>`: runs
//!   `ProvideCompletions` with `uri`, `position` and a `CompletionContext`
//!   whose trigger kind is `Invoke`, then maps each suggestion to a
//!   `CompletionItem` (`label`, `kind`, `detail`, `insert_text`).
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Completions
//!   failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - Cancellation and `Ok(None)` return an empty item list.
//! - `documentation` is always empty; text edits, commands and additional text
//!   edits are not mapped.
//! - The trigger kind is always `Invoke`; only `trigger_character` is
//!   forwarded.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::{
	DTO::{CompletionContext, Position},
	Registry::Trait as _,
};
use Vine::Generated::{
	CompletionItem,
	ProvideCompletionItemsRequest,
	ProvideCompletionItemsResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests completions and maps the suggestions into `CompletionItem`s.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCompletionItemsRequest,
) -> Result<Response<ProvideCompletionItemsResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing completions for provider {}",
		Request.provider_handle
	);

	let DocumentURI = Url::parse(
		Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
	)
	.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Position_ = Request.position.as_ref();

	let ContextDTO = CompletionContext::Struct {
		TriggerCharacter:match Request.trigger_character.is_empty() {
			true => None,

			false => Some(Request.trigger_character.clone()),
		},

		TriggerKind:CompletionContext::TriggerKind::Enum::Invoke,
	};

	let Forward = Service.Environment.ProvideCompletions(
		DocumentURI,
		Position::Struct {
			Column:Position_.map(|P| P.character).unwrap_or(0),

			LineNumber:Position_.map(|P| P.line).unwrap_or(0),
		},
		ContextDTO,
		None,
	);

	let Outcome = M!(Take_Some_Or(
		Service.RunCancellable("ProvideCompletionItems", Forward).await,
		Outcome,
		{
			return Ok(Response::new(ProvideCompletionItemsResponse {
				items:Vec::new(),
			}));
		}
	));

	match Outcome {
		Ok(Some(List)) => {
			Ok(Response::new(ProvideCompletionItemsResponse {
				items:List
					.Suggestions
					.iter()
					.map(|S| {
						CompletionItem {
							detail:M!(S.Detail.clone() |> Default),
							documentation:Vec::new(),
							insert_text:S
								.InsertText
								.as_ref()
								.and_then(|V| V.as_str())
								.unwrap_or("")
								.to_string(),
							kind:format!("{}", S.Kind),
							label:M!(S
							.Label
							.as_str()
							.map(|L| L.to_string())
							|> Default),
						}
					})
					.collect(),
			}))
		},

		Ok(None) => {
			Ok(Response::new(ProvideCompletionItemsResponse {
				items:Vec::new(),
			}))
		},

		Err(Error) => {
			Err(Status::internal(format!("Completions failed: {}", Error)))
		},
	}
}
