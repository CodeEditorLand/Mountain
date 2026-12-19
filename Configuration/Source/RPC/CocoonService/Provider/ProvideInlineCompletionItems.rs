//! # Mountain::RPC::CocoonService::Provider::ProvideInlineCompletionItems
//!
//! ## What this is
//!
//! `ProvideInlineCompletionItems` gRPC handler: forwards the request (URI,
//! position, `{triggerKind, selectedCompletionInfo}`) to Cocoon and maps the
//! `{items}` or array reply into proto `InlineCompletionItem`s
//! (`insert_text`/`text` alias, `command`, `is_snippet`); empty text is
//! skipped.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; cancellation and provider errors:
//!   the default empty response.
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

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let PositionDTO_ = Position::Struct { Column:Character, LineNumber:Line };

	let Context = json!({
		"selectedCompletionInfo": Request.context.as_ref()
			.map(|C| C.selected_completion_info.as_str())
			.unwrap_or(""),
		"triggerKind": Request.context.as_ref().map(|C| C.trigger_kind).unwrap_or(0),
	});

	let Forward = Service.environment.ProvideInlineCompletionItems(
		DocumentURI,
		PositionDTO_,
		Context,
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

			let Items:Vec<InlineCompletionItem> = ItemsArr
				.iter()
				.filter_map(|Item| {
					let InsertText =
						M!(Alias_Text(Item, "insertText", "text", ""));

					match InsertText.is_empty() {
						true => return None,
						false => {},
					}

					let IsSnippet =
						M!(Item |> Key("isSnippet") |> Flagged |> Or(false));

					let Command = M!(Item
						|> Key("command")
						|> Child("command")
						|> Texted
						|> Or_Else(|| M!(Item |> Key("command") |> Texted))
						|> Default)
					.to_string();

					// prost generates snake_case field names from proto
					// PascalCase.
					Some(InlineCompletionItem {
						command:Command,
						insert_text:InsertText.to_string(), /* Range hydration deferred to Mountain's
						                                     * provider impl */
						is_snippet:IsSnippet,
						range:None,
					})
				})
				.collect();

			Ok(Response::new(ProvideInlineCompletionResponse { items:Items }))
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
