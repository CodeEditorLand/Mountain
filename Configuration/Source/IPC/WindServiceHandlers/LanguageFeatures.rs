//! # LibraryMountain::IPC::WindServiceHandlers::LanguageFeatures: Sky language-feature IPC bridge
//!
//! ## Contract
//!
//! - `Matches(<Command>) -> bool`: true for the `language:provide*` /
//!   `language:prepareRename` channels that Sky's Monaco language-feature
//!   providers call; hierarchy channels and `language:cancelRequest` stay with
//!   their existing dispatch arms.
//! - `Route(<RunTime>, <Command>, <Arguments>) -> Result<Value, String>`:
//!   reads the single object payload from `Arguments[0]`, resolves `uri` and
//!   `position` (`{line, character}` is zero-based, `{lineNumber, column}` is
//!   1-based) into the zero-based `Position::Struct` DTO, and forwards to the
//!   matching `Environment::LanguageFeatureProvider` method. The FeatureMethods
//!   layer converts the DTO to the extension host's 1-based wire position; the
//!   raw forwards build that wire shape themselves through `WirePosition`.
//! - `MUST` route `language:provideCompletions`,
//!   `language:provideHover`, `language:provideDefinition`,
//!   `language:provideTypeDefinition`, `language:provideDeclaration`,
//!   `language:provideImplementation`, `language:provideReferences`,
//!   `language:provideDocumentFormattingEdits`,
//!   `language:provideDocumentRangeFormattingEdits` and
//!   `language:provideOnTypeFormattingEdits` through
//!   `ProviderLookup::ProvideRawValue` because their extension-host replies
//!   carry `$mid` URI components, the compressed suggest DTO, or the
//!   `{ range, text }` formatting edit shape, which the typed
//!   `Common::LanguageFeature` DTOs do not deserialise; hover is raw so the
//!   extHost `canIncreaseVerbosity`/`canDecreaseVerbosity` fields survive.
//!   Those raw argument vectors carry `WirePosition` (`lineNumber`/`column`
//!   one-based) and Monaco flat ranges because they bypass the FeatureMethods
//!   conversion.
//! - `MUST` bind the payload's `requestId` as
//!   `MountainEnvironment::WithRequestIdentifier` around every provider
//!   forward so `language:cancelRequest` can cancel it.
//! - `MUST` answer a missing URI or a provider error with `Value::Null` rather
//!   than failing the renderer's provider call; the error is logged under the
//!   `language` tag.
//! - Refuses an unknown channel with `Err("Method not found: ...")`.
//!
//! ## Limits
//!
//! - Does not forward call/type hierarchy channels; their existing arms still
//!   own them.
//! - Does not resolve semantic-token legends, signature-help trigger
//!   characters, on-type trigger characters or code-action metadata from the
//!   registration options: `ProviderRegistrationDTO.Options` is not exposed
//!   through IPC yet.
//! - Does not bridge document drop/paste edits, multi-document highlights or
//!   color presentations; Mountain has no provider method for them.

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::Trait as _,
	},
};
use serde::Serialize;
use serde_json::{Value, json};
use url::Url;

use crate::{
	Environment::LanguageFeatureProvider::ProviderLookup::ProvideRawValue,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Channels this bridge owns.
const Channels:&[&str] = &[
	"language:provideHover",
	"language:provideCompletions",
	"language:provideDefinition",
	"language:provideTypeDefinition",
	"language:provideDeclaration",
	"language:provideImplementation",
	"language:provideReferences",
	"language:provideDocumentSymbols",
	"language:provideCodeActions",
	"language:provideCodeLenses",
	"language:provideDocumentFormattingEdits",
	"language:provideDocumentRangeFormattingEdits",
	"language:provideOnTypeFormattingEdits",
	"language:provideRenameEdits",
	"language:prepareRename",
	"language:provideInlayHints",
	"language:provideFoldingRanges",
	"language:provideSemanticTokens",
	"language:provideDocumentRangeSemanticTokens",
	"language:provideSignatureHelp",
	"language:provideSelectionRanges",
	"language:provideLinkedEditingRanges",
	"language:provideDocumentHighlights",
	"language:provideDocumentLinks",
	"language:provideDocumentColors",
	"language:provideInlineValues",
	"language:provideEvaluatableExpression",
	"language:provideNewSymbolNames",
	"language:provideStructuralDiff",
	"language:provideWorkspaceSymbols",
];

/// Returns true when `Command` is owned by this bridge.
pub fn Matches(Command:&str) -> bool { Channels.contains(&Command) }

/// Reads the payload URI from `uri` or `resource`.
fn UriOf(Payload:&Value) -> Option<Url> {
	let Raw = Payload.get("uri").or_else(|| Payload.get("resource"))?;

	let Text = match Raw {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				External.to_string()
			} else if let Some(Value_) =
				Object.get("value").and_then(Value::as_str)
			{
				Value_.to_string()
			} else {
				let Scheme = Object
					.get("scheme")
					.and_then(Value::as_str)
					.unwrap_or("file");

				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				format!("{}://{}{}", Scheme, Authority, Path)
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}

/// Converts one `{line, character}` (0-based) or `{lineNumber, column}`
/// (1-based) value into the zero-based provider position DTO.
fn PositionFrom(Value:&Value) -> Position::Struct {
	let Line = Value
		.get("line")
		.or_else(|| Value.get("lineNumber"))
		.and_then(Value::as_u64)
		.unwrap_or(0);

	let Character = Value
		.get("character")
		.or_else(|| Value.get("column"))
		.and_then(Value::as_u64)
		.unwrap_or(0);

	let OneBased = Value.get("line").is_none()
		&& Value.get("character").is_none()
		&& (Value.get("lineNumber").is_some()
			|| Value.get("column").is_some());

	let (LineNumber, Column) = match OneBased {
		true => (
			Line.saturating_sub(1) as u32,
			Character.saturating_sub(1) as u32,
		),

		false => (Line as u32, Character as u32),
	};

	Position::Struct { LineNumber, Column }
}

/// Builds the 1-based `lineNumber`/`column` shape the extension host expects.
///
/// `ProviderLookup::ProvideRawValue` bypasses the FeatureMethods wire
/// conversion, so raw forwards must carry this shape themselves.
fn WirePosition(Position_:&Position::Struct) -> Value {
	json!({
		"lineNumber": Position_.LineNumber.saturating_add(1),
		"column": Position_.Column.saturating_add(1),
	})
}

/// Reads the payload position, defaulting to line 0 / column 0.
fn PositionOf(Payload:&Value) -> Position::Struct {
	let Raw = Payload.get("position").cloned().unwrap_or(Value::Null);

	PositionFrom(&Raw)
}

/// Reads the payload positions array into provider positions.
fn PositionsOf(Payload:&Value) -> Vec<Position::Struct> {
	Payload
		.get("positions")
		.and_then(Value::as_array)
		.map(|Items| Items.iter().map(PositionFrom).collect())
		.unwrap_or_default()
}

/// The tagged URI shape the extension host expects.
fn TaggedUri(URI:&Url) -> Value {
	json!({ "external": URI.to_string(), "$mid": 1 })
}

/// The payload's cancellation request id, when present.
fn RequestIdOf(Payload:&Value) -> Option<String> {
	Payload
		.get("requestId")
		.and_then(Value::as_str)
		.filter(|Id| !Id.is_empty())
		.map(str::to_string)
}

/// Serialises a provider outcome; errors become `null` after a warning.
fn JsonOf<T:Serialize>(
	Outcome:Result<Option<T>, Error_Common::Enum>,
) -> Result<Value, String> {
	match Outcome {
		Ok(Some(Value_)) => {
			serde_json::to_value(Value_).map_err(|Error| Error.to_string())
		},

		Ok(None) => Ok(Value::Null),

		Err(Error) => {
			dev_log!(
				"language",
				"warn: language feature provider error: {}",
				Error
			);

			Ok(Value::Null)
		},
	}
}

/// Routes one language-feature IPC call.
///
/// # Errors
///
/// Returns an error only for an unknown channel; provider errors and missing
/// URIs answer `Value::Null`.
pub async fn Route(
	RunTime:Arc<ApplicationRunTime>,

	Command:&str,

	Arguments:&[Value],
) -> Result<Value, String> {
	let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

	let RequestId = RequestIdOf(&Payload);

	RunTime
		.Environment
		.WithRequestIdentifier(RequestId, async {
			let Outcome = match Command {
				"language:provideHover" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,
							ProviderType::Enum::Hover,
							&URI,
							vec![
								TaggedUri(&URI),
								WirePosition(&Position_),
							],
						)
						.await,
					)
				},

				"language:provideCompletions" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					// Monaco's completion context uses the extension-host wire
					// discriminants (0 Invoke, 1 TriggerCharacter, 2 Incomplete), so
					// it is forwarded raw instead of through the 1/2-only
					// `CompletionContext` DTO.
					let Context = Payload
						.get("context")
						.cloned()
						.unwrap_or_else(|| json!({ "triggerKind": 0 }));

					let Token = Payload.get("token").cloned().unwrap_or(Value::Null);

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,
							ProviderType::Enum::Completion,
							&URI,
							vec![
								TaggedUri(&URI),
								WirePosition(&Position_),
								Context,
								Token,
							],
						)
						.await,
					)
				},

				"language:provideDefinition"
				| "language:provideTypeDefinition"
				| "language:provideDeclaration"
				| "language:provideImplementation" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					let Provider = match Command {
						"language:provideTypeDefinition" => {
							ProviderType::Enum::TypeDefinition
						},

						"language:provideDeclaration" => {
							ProviderType::Enum::Declaration
						},

						"language:provideImplementation" => {
							ProviderType::Enum::Implementation
						},

						_ => ProviderType::Enum::Definition,
					};

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,
							Provider,
							&URI,
							vec![TaggedUri(&URI), WirePosition(&Position_)],
						)
						.await,
					)
				},

				"language:provideReferences" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					let Context = Payload
						.get("context")
						.cloned()
						.unwrap_or_else(|| json!({ "includeDeclaration": true }));

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,
							ProviderType::Enum::References,
							&URI,
							vec![
								TaggedUri(&URI),
								WirePosition(&Position_),
								Context,
							],
						)
						.await,
					)
				},

				"language:provideDocumentSymbols" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					JsonOf(RunTime.Environment.ProvideDocumentSymbols(URI).await)
				},

				"language:provideCodeActions" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let Context = Payload.get("context").cloned().unwrap_or(json!({}));

					JsonOf(
						RunTime
							.Environment
							.ProvideCodeActions(URI, Range, Context)
							.await,
					)
				},

				"language:provideCodeLenses" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					JsonOf(RunTime.Environment.ProvideCodeLenses(URI).await)
				},

				"language:provideDocumentFormattingEdits" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,
							ProviderType::Enum::DocumentFormatting,
							&URI,
							vec![TaggedUri(&URI), Options],
						)
						.await,
					)
				},

				"language:provideDocumentRangeFormattingEdits" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,
							ProviderType::Enum::DocumentRangeFormatting,
							&URI,
							vec![TaggedUri(&URI), Range, Options],
						)
						.await,
					)
				},

				"language:provideOnTypeFormattingEdits" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					let Character = Payload
						.get("character")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,
							ProviderType::Enum::OnTypeFormatting,
							&URI,
							vec![
								TaggedUri(&URI),
								WirePosition(&Position_),
								json!(Character),
								Options,
							],
						)
						.await,
					)
				},

				"language:provideRenameEdits" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					let NewName = Payload
						.get("newName")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					JsonOf(
						RunTime
							.Environment
							.ProvideRenameEdits(URI, Position_, NewName)
							.await,
					)
				},

				"language:prepareRename" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					JsonOf(RunTime.Environment.PrepareRename(URI, Position_).await)
				},

				"language:provideInlayHints" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					JsonOf(RunTime.Environment.ProvideInlayHints(URI, Range).await)
				},

				"language:provideFoldingRanges" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					JsonOf(RunTime.Environment.ProvideFoldingRanges(URI).await)
				},

				"language:provideSemanticTokens" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					JsonOf(RunTime.Environment.ProvideSemanticTokensFull(URI).await)
				},

				"language:provideDocumentRangeSemanticTokens" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					JsonOf(
						RunTime
							.Environment
							.ProvideDocumentRangeSemanticTokens(URI, Range)
							.await,
					)
				},

				"language:provideSignatureHelp" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					let Context = Payload.get("context").cloned().unwrap_or(json!({}));

					JsonOf(
						RunTime
							.Environment
							.ProvideSignatureHelp(URI, Position_, Context)
							.await,
					)
				},

				"language:provideSelectionRanges" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Positions = PositionsOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.ProvideSelectionRanges(URI, Positions)
							.await,
					)
				},

				"language:provideLinkedEditingRanges" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.ProvideLinkedEditingRanges(URI, Position_)
							.await,
					)
				},

				"language:provideDocumentHighlights" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.ProvideDocumentHighlights(URI, Position_)
							.await,
					)
				},

				"language:provideDocumentLinks" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					JsonOf(RunTime.Environment.ProvideDocumentLinks(URI).await)
				},

				"language:provideDocumentColors" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					JsonOf(RunTime.Environment.ProvideDocumentColors(URI).await)
				},

				"language:provideInlineValues" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let Context = Payload.get("context").cloned().unwrap_or(json!({}));

					JsonOf(
						RunTime
							.Environment
							.ProvideInlineValues(URI, Range, Context)
							.await,
					)
				},

				"language:provideEvaluatableExpression" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.ProvideEvaluatableExpression(URI, Position_)
							.await,
					)
				},

				"language:provideNewSymbolNames" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let TriggerKind =
						Payload.get("triggerKind").cloned().unwrap_or(json!(0));

					JsonOf(
						RunTime
							.Environment
							.ProvideNewSymbolNames(URI, Range, TriggerKind)
							.await,
					)
				},

				"language:provideStructuralDiff" => {
					let Some(OriginalURI) = Payload
						.get("originalUri")
						.and_then(Value::as_str)
						.and_then(|Text| Url::parse(Text).ok())
					else {
						return Ok(Value::Null);
					};

					let Some(ModifiedURI) = Payload
						.get("modifiedUri")
						.and_then(Value::as_str)
						.and_then(|Text| Url::parse(Text).ok())
					else {
						return Ok(Value::Null);
					};

					let OriginalVersion = Payload
						.get("originalVersion")
						.cloned()
						.unwrap_or(Value::Null);

					let ModifiedVersion = Payload
						.get("modifiedVersion")
						.cloned()
						.unwrap_or(Value::Null);

					let Context = Payload.get("context").cloned().unwrap_or(json!({}));

					JsonOf(
						RunTime
							.Environment
							.ProvideStructuralDiff(
								OriginalURI,
								OriginalVersion,
								ModifiedURI,
								ModifiedVersion,
								Context,
							)
							.await,
					)
				},

				"language:provideWorkspaceSymbols" => {
					let Query = Payload
						.get("query")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					JsonOf(RunTime.Environment.ProvideWorkSpaceSymbols(Query).await)
				},

				_ => return Err(format!("Method not found: {}", Command)),
			};

			Outcome
		})
		.await
}
