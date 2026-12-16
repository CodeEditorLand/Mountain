//! Forward a completion request to the registered provider and project
//! the suggestions into the gRPC `CompletionItem` shape.
use FactoryMacro::T;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::{
	DTO::{CompletionContext, Position},
	Registry::Trait as _,
};
use ::Vine::Generated::{
	CompletionItem,
	ProvideCompletionItemsRequest,
	ProvideCompletionItemsResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCompletionItemsRequest,
) -> Result<Response<ProvideCompletionItemsResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing completions for provider {}",
		Request.provider_handle
	);

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Position_ = Request.position.as_ref();

	let PositionDTO_ = Position::Struct {
		LineNumber:Position_.map(|P| P.line).unwrap_or(0),

		Column:Position_.map(|P| P.character).unwrap_or(0),
	};

	let ContextDTO = CompletionContext::Struct {
		TriggerKind:CompletionContext::TriggerKind::Enum::Invoke,

		TriggerCharacter:match Request.trigger_character.is_empty() {
			true => None,

			false => Some(Request.trigger_character.clone()),
		},
	};

	let Forward = Service.environment.ProvideCompletions(
		DocumentURI,
		PositionDTO_,
		ContextDTO,
		None,
	);

	let Outcome =
		match Service.RunCancellable("ProvideCompletionItems", Forward).await {
			Some(Outcome) => Outcome,

			None => {
				return Ok(Response::new(ProvideCompletionItemsResponse {
					items:Vec::new(),
				}));
			},
		};

	match Outcome {
		Ok(Some(List)) => {
			let Items = List
				.Suggestions
				.iter()
				.map(|S| {
					CompletionItem {
						label:T!(S
							.Label
							.as_str()
							.map(|L| L.to_string())
							|> Default),
						kind:format!("{}", S.Kind),
						detail:T!(S.Detail.clone() |> Default),
						documentation:Vec::new(),
						insert_text:S
							.InsertText
							.as_ref()
							.and_then(|V| V.as_str())
							.unwrap_or("")
							.to_string(),
					}
				})
				.collect();

			Ok(Response::new(ProvideCompletionItemsResponse { items:Items }))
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
