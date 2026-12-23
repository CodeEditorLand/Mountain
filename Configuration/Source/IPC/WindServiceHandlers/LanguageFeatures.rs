//! # LibraryMountain::IPC::WindServiceHandlers::LanguageFeatures: Sky language-feature IPC bridge
//!
//! ## Contract
//!
//! - `Matches(<Command>) -> bool`: true for the `language:provide*` /
//!   `language:prepareRename` channels, the `language:prepare*Hierarchy` /
//!   `language:provide*Hierarchy*` traversal channels, and the lifecycle
//!   resolve/release channels that Sky's Monaco language-feature providers
//!   call; `language:cancelRequest` stays with its existing dispatch arm.
//! - `Route(<RunTime>, <Command>, <Arguments>) -> Result<Value, String>`: reads
//!   the single object payload from `Arguments[0]`, resolves `uri` and
//!   `position` (`{line, character}` is zero-based, `{lineNumber, column}` is
//!   1-based) into the zero-based `Position::Struct` DTO, and forwards to the
//!   matching `Environment::LanguageFeatureProvider` method. The FeatureMethods
//!   layer converts the DTO to the extension host's 1-based wire position; the
//!   raw forwards build that wire shape themselves through `WirePosition`.
//! - `MUST` route `language:provideCompletions`, `language:provideHover`,
//!   `language:provideDefinition`, `language:provideTypeDefinition`,
//!   `language:provideDeclaration`, `language:provideImplementation`,
//!   `language:provideReferences`, `language:provideDocumentFormattingEdits`,
//!   `language:provideDocumentRangeFormattingEdits`,
//!   `language:provideDocumentRangesFormattingEdits` and
//!   `language:provideOnTypeFormattingEdits` through
//!   `ProviderLookup::ProvideRawValue` because their extension-host replies
//!   carry `$mid` URI components, the compressed suggest DTO, or the `{ range,
//!   text }` formatting edit shape, which the typed `Common::LanguageFeature`
//!   DTOs do not deserialise; hover is raw so the extHost
//!   `canIncreaseVerbosity`/`canDecreaseVerbosity` fields survive, and
//!   `language:provideHover` forwards the payload's `context` object
//!   (`includeDeclaration`, `verbosity`) as the provider's context argument,
//!   defaulting to `{}` when absent. Those raw argument vectors carry
//!   `WirePosition` (`lineNumber`/`column` one-based) and Monaco flat ranges
//!   because they bypass the FeatureMethods conversion.
//!   `language:provideDocumentRangesFormattingEdits` forwards through
//!   `Forward::Request_Method` with the explicit
//!   `$provideDocumentRangesFormattingEdits` method because its provider kind
//!   maps to the single-range method.
//! - `MUST` route `language:provideColorPresentations`,
//!   `language:provideMultiDocumentHighlights`,
//!   `language:provideDocumentOnDropEdits`, `language:prepareDocumentPaste` and
//!   `language:providePasteEdits` to the matching `Registry::Trait` method; the
//!   drop/paste payloads default a missing `dataTransfer` to `{ items: [] }`.
//! - `MUST` bind the payload's `requestId` as
//!   `MountainEnvironment::WithRequestIdentifier` around every provider forward
//!   so `language:cancelRequest` can cancel it.
//! - Semantic-token channels forward the renderer's `previousResultId` (a
//!   string) to `ProvideSemanticTokensFullWithPrevious` /
//!   `ProvideDocumentRangeSemanticTokensWithPrevious`. The full-token feature
//!   method appends it as the extHost `$provideDocumentSemanticTokens` third
//!   positional argument (Cocoon coerces the numeric string to the number the
//!   compiled extHost adapter keys its previous results by); range tokens
//!   forward the normalized range only because the compiled
//!   `$provideDocumentRangeSemanticTokens(handle, resource, range, token)`
//!   takes no previous result id.
//! - `MUST` answer a missing URI or a provider error with `Value::Null` rather
//!   than failing the renderer's provider call; the error is logged under the
//!   `language` tag.
//! - `MUST` answer the six newer channels that Sky's `InstallLanguageFeatures`
//!   bridge calls and the Wind channel enum declares:
//!   `language:provideDocumentRangesFormattingEdits`,
//!   `language:provideColorPresentations`,
//!   `language:provideMultiDocumentHighlights`,
//!   `language:provideDocumentOnDropEdits`, `language:prepareDocumentPaste` and
//!   `language:providePasteEdits`.
//! - `MUST` route the two-phase resolve/release channels by the provider handle
//!   carried in the payload: `language:resolveCompletionItem`,
//!   `language:resolveCodeAction`, `language:resolveInlayHint`,
//!   `language:resolveDocumentLink`, `language:resolveWorkspaceSymbol`,
//!   `language:resolvePasteEdit`, `language:resolveDropEdit`,
//!   `language:resolveCodeLens`, their `language:release*` counterparts, and
//!   the `$releaseHover`/`$releaseSignatureHelp`/
//!   `$releaseDocumentSemanticTokens`/`$releaseCallHierarchy`/
//!   `$releaseTypeHierarchy` notifications. Resolve calls answer the extHost
//!   reply (`Value::Null` when the provider is unknown or answers `null`);
//!   release calls answer `Value::Null`.
//! - `MUST` route the hierarchy channels `language:prepareCallHierarchy`,
//!   `language:provideCallHierarchyIncomingCalls`,
//!   `language:provideCallHierarchyOutgoingCalls`,
//!   `language:prepareTypeHierarchy`, `language:provideTypeHierarchySupertypes`
//!   and `language:provideTypeHierarchySubtypes` to the matching
//!   `Registry::Trait` method so Sky's workbench hierarchy providers reach the
//!   registered Cocoon provider (the prepare replies are annotated with
//!   `_providerHandle`, and traversal payloads carry `{ handle, sessionId,
//!   itemId }`).
//! - `MUST` reconcile the provider lifecycle against the live
//!   `LanguageProviders` map at the start of every route call so RPC-boundary
//!   registrations/unregistrations cannot leave stale provider, session or
//!   inline-completion entries behind.
//! - `MUST` route the inline-completion lifecycle channels
//!   `language:handleInlineCompletionDidShow`,
//!   `language:handleInlineCompletionPartialAccept`,
//!   `language:handleInlineCompletionEndOfLifetime`,
//!   `language:handleInlineCompletionRejection`,
//!   `language:freeInlineCompletionsList`,
//!   `language:handleInlineCompletionSetCurrentModelId` and
//!   `language:handleInlineCompletionSetProviderOption` as notifications to the
//!   `$handleInlineCompletion*`/`$freeInlineCompletionsList` extHost methods,
//!   validating the list against the recorded `(handle, pid)` state.
//! - `MUST` answer `language:getRegistrationMetadata` with the aggregated
//!   `LanguageFeatureProvider::Metadata::RegistrationMetadata` object
//!   (canonical semantic-token legend, trigger characters, drop/paste mime
//!   types and edit kinds, code-action kinds, and per-provider entries) so
//!   Sky's wildcard providers can expose the real registration metadata.
//! - Refuses an unknown channel with `Err("Method not found: ...")`.
//!
//! ## Limits
//!
//! - Call/type hierarchy channels route here natively; the generic
//!   `DispatchMatch` hierarchy arms that used to forward them to Cocoon are
//!   unreachable for these names because `LanguageFeatures::Matches` is
//!   consulted first.
//! - Semantic-token data is re-encoded by
//!   `FeatureMethods::ProvideSemanticTokensFull`/
//!   `ProvideDocumentRangeSemanticTokens` from the provider legend into the
//!   process-wide extended legend (`Metadata::NormalizeSemanticTokenReply`), so
//!   custom types/modifiers round-trip; a token type absent from both legends
//!   still maps to `variable`. Range semantic-token `previousResultId` values
//!   are accepted from the payload but not forwarded (the compiled extHost
//!   range method has no such parameter and always answers result id `0`).
//! - Does not declare `language:provideInlineEdits` or
//!   `language:provideMappedEdits`: the compiled extension host exposes no such
//!   `ExtHostLanguageFeatures` methods, so those provider kinds are refused by
//!   `LanguageFeatureProvider` and no channel can produce a real reply. A
//!   mapped-edits channel would target the chat `ExtHostCodeMapper.$mapCode`
//!   protocol instead.
//! - Resolve/release payloads carry the provider handle explicitly (`handle` or
//!   the item's `_providerHandle`); a missing handle answers `Value::Null`
//!   rather than guessing a provider. Release notifications are
//!   fire-and-forget; delivery failures are logged, not returned.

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
	Environment::LanguageFeatureProvider::{
		FeatureMethods::{Forward, Resolve, Wire},
		ProviderLookup::ProvideRawValue,
	},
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
	"language:provideDocumentRangesFormattingEdits",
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
	"language:provideColorPresentations",
	"language:provideMultiDocumentHighlights",
	"language:provideDocumentOnDropEdits",
	"language:prepareDocumentPaste",
	"language:providePasteEdits",
	"language:provideInlineValues",
	"language:provideEvaluatableExpression",
	"language:provideNewSymbolNames",
	"language:provideStructuralDiff",
	"language:provideWorkspaceSymbols",
	"language:prepareCallHierarchy",
	"language:provideCallHierarchyIncomingCalls",
	"language:provideCallHierarchyOutgoingCalls",
	"language:prepareTypeHierarchy",
	"language:provideTypeHierarchySupertypes",
	"language:provideTypeHierarchySubtypes",
	"language:resolveCompletionItem",
	"language:resolveCodeAction",
	"language:resolveInlayHint",
	"language:resolveDocumentLink",
	"language:resolveWorkspaceSymbol",
	"language:resolvePasteEdit",
	"language:resolveDropEdit",
	"language:resolveCodeLens",
	"language:releaseCompletionItems",
	"language:releaseCodeActions",
	"language:releaseInlayHints",
	"language:releaseDocumentLinks",
	"language:releaseWorkspaceSymbols",
	"language:releasePasteEdits",
	"language:releaseDocumentOnDropEdits",
	"language:releaseCodeLenses",
	"language:releaseHover",
	"language:releaseSignatureHelp",
	"language:releaseDocumentSemanticTokens",
	"language:releaseCallHierarchy",
	"language:releaseTypeHierarchy",
	"language:handleInlineCompletionDidShow",
	"language:handleInlineCompletionPartialAccept",
	"language:handleInlineCompletionEndOfLifetime",
	"language:handleInlineCompletionRejection",
	"language:freeInlineCompletionsList",
	"language:handleInlineCompletionSetCurrentModelId",
	"language:handleInlineCompletionSetProviderOption",
	"language:getRegistrationMetadata",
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

/// Reads an optional semantic-token previous result id as a string.
///
/// The renderer sends the extHost adapter result id as a string; numeric
/// values and `{ previousResultId | resultId | id }` DTOs are accepted for the
/// MainThread and legacy senders.
fn PreviousResultIdOf(Payload:&Value) -> Option<String> {
	fn TextOf(Value:&Value) -> Option<String> {
		match Value {
			Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

			Value::Number(Number) => {
				Number.as_u64().map(|Value_| Value_.to_string())
			},

			Value::Object(Object) => {
				Object
					.get("previousResultId")
					.or_else(|| Object.get("resultId"))
					.or_else(|| Object.get("id"))
					.and_then(TextOf)
			},

			_ => None,
		}
	}

	Payload
		.get("previousResultId")
		.or_else(|| Payload.get("previous_result_id"))
		.and_then(TextOf)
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
		&& (Value.get("lineNumber").is_some() || Value.get("column").is_some());

	let (LineNumber, Column) = match OneBased {
		true => {
			(Line.saturating_sub(1) as u32, Character.saturating_sub(1) as u32)
		},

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
		"column": Position_.Column.saturating_add(1),
		"lineNumber": Position_.LineNumber.saturating_add(1),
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
	json!({ "$mid": 1, "external": URI.to_string() })
}

/// The payload's cancellation request id, when present.
fn RequestIdOf(Payload:&Value) -> Option<String> {
	Payload
		.get("requestId")
		.and_then(Value::as_str)
		.filter(|Id| !Id.is_empty())
		.map(str::to_string)
}

/// Reads the provider handle from `handle` or the item's `_providerHandle`.
fn HandleOf(Payload:&Value, ItemField:&str) -> Option<u32> {
	let Raw = Payload
		.get("handle")
		.or_else(|| {
			Payload.get(ItemField).and_then(|Item| Item.get("_providerHandle"))
		})
		.or_else(|| Payload.get("_providerHandle"))
		.and_then(Value::as_u64)?;

	Some(Raw as u32)
}

/// Reads one named payload field with a `null` fallback.
fn FieldOf(Payload:&Value, Name:&str) -> Value {
	Payload.get(Name).cloned().unwrap_or(Value::Null)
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

	crate::Environment::LanguageFeatureProvider::ProviderLookup::ReconcileLifecycle(
		&RunTime.Environment,
	);

	RunTime
		.Environment
		.WithRequestIdentifier(RequestId, async {
			let Outcome = match Command {
				"language:provideHover" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					// Forward the ext-host `HoverContext` (includeDeclaration,
					// verbosity) when the caller supplied an object; default
					// to an empty context otherwise.
					let Context = match Payload.get("context") {
						Some(Value::Object(_)) => {
							Payload.get("context").cloned().unwrap_or_else(|| json!({}))
						},

						_ => json!({}),
					};

					JsonOf(
						ProvideRawValue(
							&RunTime.Environment,

							ProviderType::Enum::Hover,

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
						Resolve::CompletionItemsRaw(
							&RunTime.Environment,

							URI,

							Position_,

							Context,

							Token,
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

					let PreviousResultId = PreviousResultIdOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.ProvideSemanticTokensFullWithPrevious(
								URI,

								PreviousResultId,
							)
							.await,
					)
				},

				"language:provideDocumentRangeSemanticTokens" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let PreviousResultId = PreviousResultIdOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.ProvideDocumentRangeSemanticTokensWithPrevious(
								URI,

								Range,

								PreviousResultId,
							)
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

				"language:provideDocumentRangesFormattingEdits" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Ranges =
						Payload.get("ranges").cloned().unwrap_or(json!([]));

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					JsonOf(
						Forward::Request_Method(
							&RunTime.Environment,

							ProviderType::Enum::DocumentRangeFormatting,

							&URI,

							"$provideDocumentRangesFormattingEdits",

							vec![
								TaggedUri(&URI),

								Wire::Ranges(&Ranges),

								Options,
							],
						)
						.await,
					)
				},

				"language:provideColorPresentations" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let ColorInfo = match Payload.get("colorInfo") {
						Some(Info) => Info.clone(),

						None => match (Payload.get("color"), Payload.get("range")) {
							(Some(Color), Some(Range)) => {
								json!({ "color": Color, "range": Range })
							},

							_ => {
								Payload.get("color").cloned().unwrap_or(json!({}))
							},
						},
					};

					JsonOf(
						RunTime
							.Environment
							.ProvideColorPresentations(URI, ColorInfo)
							.await,
					)
				},

				"language:provideMultiDocumentHighlights" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					let OtherDocuments = Payload
						.get("otherDocuments")
						.or_else(|| Payload.get("otherModels"))
						.cloned()
						.unwrap_or(json!([]));

					JsonOf(
						RunTime
							.Environment
							.ProvideMultiDocumentHighlights(
								URI,

								Position_,

								OtherDocuments,
							)
							.await,
					)
				},

				"language:provideDocumentOnDropEdits" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					let DataTransfer = Payload
						.get("dataTransfer")
						.or_else(|| Payload.get("dataTransferDto"))
						.cloned()
						.unwrap_or(json!({ "items": [] }));

					JsonOf(
						RunTime
							.Environment
							.ProvideDocumentOnDropEdits(
								URI,

								Position_,

								DataTransfer,
							)
							.await,
					)
				},

				"language:prepareDocumentPaste" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Ranges =
						Payload.get("ranges").cloned().unwrap_or(json!([]));

					let DataTransfer = Payload
						.get("dataTransfer")
						.or_else(|| Payload.get("dataTransferDto"))
						.cloned()
						.unwrap_or(json!({ "items": [] }));

					JsonOf(
						RunTime
							.Environment
							.PrepareDocumentPaste(URI, Ranges, DataTransfer)
							.await,
					)
				},

				"language:providePasteEdits" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Ranges =
						Payload.get("ranges").cloned().unwrap_or(json!([]));

					let DataTransfer = Payload
						.get("dataTransfer")
						.or_else(|| Payload.get("dataTransferDto"))
						.cloned()
						.unwrap_or(json!({ "items": [] }));

					let Context =
						Payload.get("context").cloned().unwrap_or(json!({}));

					JsonOf(
						RunTime
							.Environment
							.ProvidePasteEdits(
								URI,

								Ranges,

								DataTransfer,

								Context,
							)
							.await,
					)
				},

				// ---- call/type hierarchy ----
				"language:prepareCallHierarchy" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.PrepareCallHierarchy(URI, Position_)
							.await,
					)
				},

				"language:provideCallHierarchyIncomingCalls" => {
					JsonOf(
						RunTime
							.Environment
							.ProvideCallHierarchyIncomingCalls(Payload.clone())
							.await,
					)
				},

				"language:provideCallHierarchyOutgoingCalls" => {
					JsonOf(
						RunTime
							.Environment
							.ProvideCallHierarchyOutgoingCalls(Payload.clone())
							.await,
					)
				},

				"language:prepareTypeHierarchy" => {
					let Some(URI) = UriOf(&Payload) else {
						return Ok(Value::Null);
					};

					let Position_ = PositionOf(&Payload);

					JsonOf(
						RunTime
							.Environment
							.PrepareTypeHierarchy(URI, Position_)
							.await,
					)
				},

				"language:provideTypeHierarchySupertypes" => {
					JsonOf(
						RunTime
							.Environment
							.ProvideTypeHierarchySupertypes(Payload.clone())
							.await,
					)
				},

				"language:provideTypeHierarchySubtypes" => {
					JsonOf(
						RunTime
							.Environment
							.ProvideTypeHierarchySubtypes(Payload.clone())
							.await,
					)
				},

				// ---- two-phase resolve callbacks ----
				"language:resolveCompletionItem" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::Completion,

							"$resolveCompletionItem",

							Handle,

							vec![FieldOf(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveCodeAction" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::CodeAction,

							"$resolveCodeAction",

							Handle,

							vec![FieldOf(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveInlayHint" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::InlayHint,

							"$resolveInlayHint",

							Handle,

							vec![FieldOf(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveDocumentLink" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::DocumentLink,

							"$resolveDocumentLink",

							Handle,

							vec![FieldOf(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveWorkspaceSymbol" => {
					let Some(Handle) = HandleOf(&Payload, "symbol") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::WorkspaceSymbol,

							"$resolveWorkspaceSymbol",

							Handle,

							vec![FieldOf(&Payload, "symbol")],
						)
						.await,
					)
				},

				"language:resolvePasteEdit" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::DocumentPasteEdit,

							"$resolvePasteEdit",

							Handle,

							vec![FieldOf(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveDropEdit" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::DocumentDropEdit,

							"$resolveDropEdit",

							Handle,

							vec![FieldOf(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveCodeLens" => {
					let Some(Handle) = HandleOf(&Payload, "symbol") else {
						return Ok(Value::Null);
					};

					JsonOf(
						Resolve::Fn(
							&RunTime.Environment,

							ProviderType::Enum::CodeLens,

							"$resolveCodeLens",

							Handle,

							vec![FieldOf(&Payload, "symbol")],
						)
						.await,
					)
				},

				// ---- release callbacks ----
				"language:releaseCompletionItems" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::Completion,

						"$releaseCompletionItems",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseCodeActions" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::CodeAction,

						"$releaseCodeActions",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseInlayHints" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::InlayHint,

						"$releaseInlayHints",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseDocumentLinks" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::DocumentLink,

						"$releaseDocumentLinks",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseWorkspaceSymbols" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::WorkspaceSymbol,

						"$releaseWorkspaceSymbols",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releasePasteEdits" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::DocumentPasteEdit,

						"$releasePasteEdits",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseDocumentOnDropEdits" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::DocumentDropEdit,

						"$releaseDocumentOnDropEdits",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseCodeLenses" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::CodeLens,

						"$releaseCodeLenses",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseHover" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::Hover,

						"$releaseHover",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseSignatureHelp" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::SignatureHelp,

						"$releaseSignatureHelp",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseDocumentSemanticTokens" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::SemanticTokens,

						"$releaseDocumentSemanticTokens",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseCallHierarchy" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::CallHierarchy,

						"$releaseCallHierarchy",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				"language:releaseTypeHierarchy" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::Release(
						&RunTime.Environment,

						ProviderType::Enum::TypeHierarchy,

						"$releaseTypeHierarchy",

						Handle,

						FieldOf(&Payload, "id"),
					)
					.await)
				},

				// ---- inline-completion lifecycle callbacks ----
				"language:handleInlineCompletionDidShow" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::InlineLifecycle(
						"$handleInlineCompletionDidShow",

						vec![
							json!(Handle),

							FieldOf(&Payload, "pid"),

							FieldOf(&Payload, "idx"),

							FieldOf(&Payload, "updatedInsertText"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionPartialAccept" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::InlineLifecycle(
						"$handleInlineCompletionPartialAccept",

						vec![
							json!(Handle),

							FieldOf(&Payload, "pid"),

							FieldOf(&Payload, "idx"),

							FieldOf(&Payload, "acceptedCharacters"),

							FieldOf(&Payload, "info"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionEndOfLifetime" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::InlineLifecycle(
						"$handleInlineCompletionEndOfLifetime",

						vec![
							json!(Handle),

							FieldOf(&Payload, "pid"),

							FieldOf(&Payload, "idx"),

							FieldOf(&Payload, "reason"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionRejection" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::InlineLifecycle(
						"$handleInlineCompletionRejection",

						vec![
							json!(Handle),

							FieldOf(&Payload, "pid"),

							FieldOf(&Payload, "idx"),
						],
					)
					.await)
				},

				"language:freeInlineCompletionsList" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::InlineLifecycle(
						"$freeInlineCompletionsList",

						vec![
							json!(Handle),

							FieldOf(&Payload, "pid"),

							FieldOf(&Payload, "reason"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionSetCurrentModelId" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::InlineLifecycle(
						"$handleInlineCompletionSetCurrentModelId",

						vec![json!(Handle), FieldOf(&Payload, "modelId")],
					)
					.await)
				},

				"language:handleInlineCompletionSetProviderOption" => {
					let Some(Handle) = HandleOf(&Payload, "id") else {
						return Ok(Value::Null);
					};

					Ok(Resolve::InlineLifecycle(
						"$handleInlineCompletionSetProviderOption",

						vec![
							json!(Handle),

							FieldOf(&Payload, "optionId"),

							FieldOf(&Payload, "valueId"),
						],
					)
					.await)
				},

				"language:getRegistrationMetadata" => {
					Ok(crate::Environment::LanguageFeatureProvider::Metadata::RegistrationMetadata(
						&RunTime.Environment,
					))
				},

				_ => return Err(format!("Method not found: {}", Command)),
			};

			Outcome
		})
		.await
}
