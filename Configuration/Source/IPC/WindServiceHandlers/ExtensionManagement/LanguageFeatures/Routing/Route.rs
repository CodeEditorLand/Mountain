//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Routing::Route::Fn: routes one language-feature IPC call, refusing only an unknown channel

/// Routes one language-feature IPC call.
///
/// # Errors
///
/// Returns an error only for an unknown channel; provider errors and missing
/// URIs answer `Value::Null`.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Command: &str,

	Arguments: &[Value],
) -> Result<Value, String> {
	let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

	let RequestID = super::super::Payload::RequestIDOf::Fn(&Payload);

	crate::Environment::Language::LanguageFeatureProvider::ProviderLookup::Lookup::ReconcileLifecycle::Fn(
		&RunTime.Environment,
	);

	RunTime
		.Environment
		.WithRequestIdentifier(RequestID, async {
			let Outcome = match Command {
				"language:provideHover" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Position_ = super::super::Position::PositionOf::Fn(&Payload);

					// Forward the ext-host `HoverContext` (includeDeclaration,
					// verbosity) when the caller supplied an object; default
					// to an empty context otherwise.
					let Context = match Payload.get("context") {
						Some(Value::Object(_)) => {
							Payload.get("context").cloned().unwrap_or_else(|| json!({}))
						},

						_ => json!({}),
					};

					super::super::Payload::JSONOf::Fn(
						ProvideRawValue(
							&RunTime.Environment,

							ProviderType::DTOProviderType::Hover,

							&URI,

							vec![
								super::super::Payload::TaggedURI::Fn(&URI),

								super::super::Position::WirePosition::Fn(&Position_),

								Context,
							],
						)
						.await,
					)
				},

				"language:provideCompletions" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					// Monaco's completion context uses the extension-host wire
					// discriminants (0 Invoke, 1 TriggerCharacter, 2 Incomplete), so
					// it is forwarded raw instead of through the 1/2-only
					// `CompletionContext` DTO.
					let Context = Payload
						.get("context")
						.cloned()
						.unwrap_or_else(|| json!({ "triggerKind": 0 }));

					let Token = Payload.get("token").cloned().unwrap_or(Value::Null);

					super::super::Payload::JSONOf::Fn(
						Resolve::CompletionItemsRaw::Fn(
							&RunTime.Environment,

							URI,

							super::super::Position::PositionOf::Fn(&Payload),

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
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Position_ = super::super::Position::PositionOf::Fn(&Payload);

					let Provider = match Command {
						"language:provideTypeDefinition" => {
							ProviderType::DTOProviderType::TypeDefinition
						},

						"language:provideDeclaration" => {
							ProviderType::DTOProviderType::Declaration
						},

						"language:provideImplementation" => {
							ProviderType::DTOProviderType::Implementation
						},

						_ => ProviderType::DTOProviderType::Definition,
					};

					super::super::Payload::JSONOf::Fn(
						ProvideRawValue(
							&RunTime.Environment,

							Provider,

							&URI,

							vec![super::super::Payload::TaggedURI::Fn(&URI), super::super::Position::WirePosition::Fn(&Position_)],
						)
						.await,
					)
				},

				"language:provideReferences" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Position_ = super::super::Position::PositionOf::Fn(&Payload);

					let Context = Payload
						.get("context")
						.cloned()
						.unwrap_or_else(|| json!({ "includeDeclaration": true }));

					super::super::Payload::JSONOf::Fn(
						ProvideRawValue(
							&RunTime.Environment,

							ProviderType::DTOProviderType::References,

							&URI,

							vec![
								super::super::Payload::TaggedURI::Fn(&URI),

								super::super::Position::WirePosition::Fn(&Position_),

								Context,
							],
						)
						.await,
					)
				},

				"language:provideDocumentSymbols" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(RunTime.Environment.ProvideDocumentSymbols(URI).await)
				},

				"language:provideCodeActions" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let Context = Payload.get("context").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideCodeActions(URI, Range, Context)
							.await,
					)
				},

				"language:provideCodeLenses" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(RunTime.Environment.ProvideCodeLenses(URI).await)
				},

				"language:provideDocumentFormattingEdits" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
						ProvideRawValue(
							&RunTime.Environment,

							ProviderType::DTOProviderType::DocumentFormatting,

							&URI,

							vec![super::super::Payload::TaggedURI::Fn(&URI), Options],
						)
						.await,
					)
				},

				"language:provideDocumentRangeFormattingEdits" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
						ProvideRawValue(
							&RunTime.Environment,

							ProviderType::DTOProviderType::DocumentRangeFormatting,

							&URI,

							vec![super::super::Payload::TaggedURI::Fn(&URI), Range, Options],
						)
						.await,
					)
				},

				"language:provideOnTypeFormattingEdits" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Position_ = super::super::Position::PositionOf::Fn(&Payload);

					let Character = Payload
						.get("character")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
						ProvideRawValue(
							&RunTime.Environment,

							ProviderType::DTOProviderType::OnTypeFormatting,

							&URI,

							vec![
								super::super::Payload::TaggedURI::Fn(&URI),

								super::super::Position::WirePosition::Fn(&Position_),

								json!(Character),

								Options,
							],
						)
						.await,
					)
				},

				"language:provideRenameEdits" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					let NewName = Payload
						.get("newName")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideRenameEdits(URI, super::super::Position::PositionOf::Fn(&Payload), NewName)
							.await,
					)
				},

				"language:prepareRename" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(RunTime.Environment.PrepareRename(URI, super::super::Position::PositionOf::Fn(&Payload)).await)
				},

				"language:provideInlayHints" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					super::super::Payload::JSONOf::Fn(RunTime.Environment.ProvideInlayHints(URI, Range).await)
				},

				"language:provideFoldingRanges" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(RunTime.Environment.ProvideFoldingRanges(URI).await)
				},

				"language:provideSemanticTokens" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideSemanticTokensFullWithPrevious(
								URI,

								super::super::Payload::PreviousResultIDOf::Fn(&Payload),
							)
							.await,
					)
				},

				"language:provideDocumentRangeSemanticTokens" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideDocumentRangeSemanticTokensWithPrevious(
								URI,

								Range,

								super::super::Payload::PreviousResultIDOf::Fn(&Payload),
							)
							.await,
					)
				},

				"language:provideSignatureHelp" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					let Context = Payload.get("context").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideSignatureHelp(URI, super::super::Position::PositionOf::Fn(&Payload), Context)
							.await,
					)
				},

				"language:provideSelectionRanges" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideSelectionRanges(URI, super::super::Position::PositionsOf::Fn(&Payload))
							.await,
					)
				},

				"language:provideLinkedEditingRanges" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideLinkedEditingRanges(URI, super::super::Position::PositionOf::Fn(&Payload))
							.await,
					)
				},

				"language:provideDocumentHighlights" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideDocumentHighlights(URI, super::super::Position::PositionOf::Fn(&Payload))
							.await,
					)
				},

				"language:provideDocumentLinks" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(RunTime.Environment.ProvideDocumentLinks(URI).await)
				},

				"language:provideDocumentColors" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(RunTime.Environment.ProvideDocumentColors(URI).await)
				},

				"language:provideInlineValues" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let Context = Payload.get("context").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideInlineValues(URI, Range, Context)
							.await,
					)
				},

				"language:provideEvaluatableExpression" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideEvaluatableExpression(URI, super::super::Position::PositionOf::Fn(&Payload))
							.await,
					)
				},

				"language:provideNewSymbolNames" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Range =
						Payload.get("range").cloned().unwrap_or(Value::Null);

					let TriggerKind =
						Payload.get("triggerKind").cloned().unwrap_or(json!(0));

					super::super::Payload::JSONOf::Fn(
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
						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"LanguageFeatures:InvalidURI",
							),
						);
					};

					let Some(ModifiedURI) = Payload
						.get("modifiedUri")
						.and_then(Value::as_str)
						.and_then(|Text| Url::parse(Text).ok())

					else {
						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"LanguageFeatures:InvalidURI",
							),
						);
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

					super::super::Payload::JSONOf::Fn(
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

					super::super::Payload::JSONOf::Fn(RunTime.Environment.ProvideWorkSpaceSymbols(Query).await)
				},

				"language:provideDocumentRangesFormattingEdits" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Ranges =
						Payload.get("ranges").cloned().unwrap_or(json!([]));

					let Options =
						Payload.get("options").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
						Forward::Request_Method::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::DocumentRangeFormatting,

							&URI,

							"$provideDocumentRangesFormattingEdits",

							vec![
								super::super::Payload::TaggedURI::Fn(&URI),

								Wire::Ranges::Fn(&Ranges),

								Options,
							],
						)
						.await,
					)
				},

				"language:provideColorPresentations" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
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

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideColorPresentations(URI, ColorInfo)
							.await,
					)
				},

				"language:provideMultiDocumentHighlights" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					let OtherDocuments = Payload
						.get("otherDocuments")
						.or_else(|| Payload.get("otherModels"))
						.cloned()
						.unwrap_or(json!([]));

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideMultiDocumentHighlights(
								URI,

								super::super::Position::PositionOf::Fn(&Payload),

								OtherDocuments,
							)
							.await,
					)
				},

				"language:provideDocumentOnDropEdits" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					let DataTransfer = Payload
						.get("dataTransfer")
						.or_else(|| Payload.get("dataTransferDTO"))
						.cloned()
						.unwrap_or(json!({ "items": [] }));

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideDocumentOnDropEdits(
								URI,

								super::super::Position::PositionOf::Fn(&Payload),

								DataTransfer,
							)
							.await,
					)
				},

				"language:prepareDocumentPaste" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Ranges =
						Payload.get("ranges").cloned().unwrap_or(json!([]));

					let DataTransfer = Payload
						.get("dataTransfer")
						.or_else(|| Payload.get("dataTransferDTO"))
						.cloned()
						.unwrap_or(json!({ "items": [] }));

					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.PrepareDocumentPaste(URI, Ranges, DataTransfer)
							.await,
					)
				},

				"language:providePasteEdits" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					let Ranges =
						Payload.get("ranges").cloned().unwrap_or(json!([]));

					let DataTransfer = Payload
						.get("dataTransfer")
						.or_else(|| Payload.get("dataTransferDTO"))
						.cloned()
						.unwrap_or(json!({ "items": [] }));

					let Context =
						Payload.get("context").cloned().unwrap_or(json!({}));

					super::super::Payload::JSONOf::Fn(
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
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.PrepareCallHierarchy(URI, super::super::Position::PositionOf::Fn(&Payload))
							.await,
					)
				},

				"language:provideCallHierarchyIncomingCalls" => {
					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideCallHierarchyIncomingCalls(Payload.clone())
							.await,
					)
				},

				"language:provideCallHierarchyOutgoingCalls" => {
					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideCallHierarchyOutgoingCalls(Payload.clone())
							.await,
					)
				},

				"language:prepareTypeHierarchy" => {
					let Some(URI) = super::super::Payload::URIOf::Fn(&Payload) else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};


					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.PrepareTypeHierarchy(URI, super::super::Position::PositionOf::Fn(&Payload))
							.await,
					)
				},

				"language:provideTypeHierarchySupertypes" => {
					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideTypeHierarchySupertypes(Payload.clone())
							.await,
					)
				},

				"language:provideTypeHierarchySubtypes" => {
					super::super::Payload::JSONOf::Fn(
						RunTime
							.Environment
							.ProvideTypeHierarchySubtypes(Payload.clone())
							.await,
					)
				},

				// ---- two-phase resolve callbacks ----
				"language:resolveCompletionItem" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::Completion,

							"$resolveCompletionItem",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveCodeAction" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::CodeAction,

							"$resolveCodeAction",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveInlayHint" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::InlayHint,

							"$resolveInlayHint",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveDocumentLink" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::DocumentLink,

							"$resolveDocumentLink",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveWorkspaceSymbol" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "symbol") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::WorkspaceSymbol,

							"$resolveWorkspaceSymbol",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "symbol")],
						)
						.await,
					)
				},

				"language:resolvePasteEdit" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::DocumentPasteEdit,

							"$resolvePasteEdit",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveDropEdit" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::DocumentDropEdit,

							"$resolveDropEdit",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "id")],
						)
						.await,
					)
				},

				"language:resolveCodeLens" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "symbol") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					super::super::Payload::JSONOf::Fn(
						Resolve::Fn::Fn(
							&RunTime.Environment,

							ProviderType::DTOProviderType::CodeLens,

							"$resolveCodeLens",

							Handle,

							vec![super::super::Payload::FieldOf::Fn(&Payload, "symbol")],
						)
						.await,
					)
				},

				// ---- release callbacks ----
				"language:releaseCompletionItems" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::Completion,

						"$releaseCompletionItems",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseCodeActions" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::CodeAction,

						"$releaseCodeActions",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseInlayHints" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::InlayHint,

						"$releaseInlayHints",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseDocumentLinks" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::DocumentLink,

						"$releaseDocumentLinks",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseWorkspaceSymbols" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::WorkspaceSymbol,

						"$releaseWorkspaceSymbols",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releasePasteEdits" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::DocumentPasteEdit,

						"$releasePasteEdits",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseDocumentOnDropEdits" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::DocumentDropEdit,

						"$releaseDocumentOnDropEdits",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseCodeLenses" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::CodeLens,

						"$releaseCodeLenses",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseHover" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::Hover,

						"$releaseHover",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseSignatureHelp" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::SignatureHelp,

						"$releaseSignatureHelp",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseDocumentSemanticTokens" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::SemanticTokens,

						"$releaseDocumentSemanticTokens",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseCallHierarchy" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::CallHierarchy,

						"$releaseCallHierarchy",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				"language:releaseTypeHierarchy" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::Release::Fn(
						&RunTime.Environment,

						ProviderType::DTOProviderType::TypeHierarchy,

						"$releaseTypeHierarchy",

						Handle,

						super::super::Payload::FieldOf::Fn(&Payload, "id"),
					)
					.await)
				},

				// ---- inline-completion lifecycle callbacks ----
				"language:handleInlineCompletionDidShow" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::InlineLifecycle::Fn(
						"$handleInlineCompletionDidShow",

						vec![
							json!(Handle),

							super::super::Payload::FieldOf::Fn(&Payload, "pid"),

							super::super::Payload::FieldOf::Fn(&Payload, "idx"),

							super::super::Payload::FieldOf::Fn(&Payload, "updatedInsertText"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionPartialAccept" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::InlineLifecycle::Fn(
						"$handleInlineCompletionPartialAccept",

						vec![
							json!(Handle),

							super::super::Payload::FieldOf::Fn(&Payload, "pid"),

							super::super::Payload::FieldOf::Fn(&Payload, "idx"),

							super::super::Payload::FieldOf::Fn(&Payload, "acceptedCharacters"),

							super::super::Payload::FieldOf::Fn(&Payload, "info"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionEndOfLifetime" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::InlineLifecycle::Fn(
						"$handleInlineCompletionEndOfLifetime",

						vec![
							json!(Handle),

							super::super::Payload::FieldOf::Fn(&Payload, "pid"),

							super::super::Payload::FieldOf::Fn(&Payload, "idx"),

							super::super::Payload::FieldOf::Fn(&Payload, "reason"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionRejection" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::InlineLifecycle::Fn(
						"$handleInlineCompletionRejection",

						vec![
							json!(Handle),

							super::super::Payload::FieldOf::Fn(&Payload, "pid"),

							super::super::Payload::FieldOf::Fn(&Payload, "idx"),
						],
					)
					.await)
				},

				"language:freeInlineCompletionsList" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::InlineLifecycle::Fn(
						"$freeInlineCompletionsList",

						vec![
							json!(Handle),

							super::super::Payload::FieldOf::Fn(&Payload, "pid"),

							super::super::Payload::FieldOf::Fn(&Payload, "reason"),
						],
					)
					.await)
				},

				"language:handleInlineCompletionSetCurrentModelId" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::InlineLifecycle::Fn(
						"$handleInlineCompletionSetCurrentModelId",

						vec![json!(Handle), super::super::Payload::FieldOf::Fn(&Payload, "modelId")],
					)
					.await)
				},

				"language:handleInlineCompletionSetProviderOption" => {
					let Some(Handle) = super::super::Payload::HandleOf::Fn(&Payload, "id") else {
						return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("LanguageFeatures:MissingRequest"));
					};

					Ok(Resolve::InlineLifecycle::Fn(
						"$handleInlineCompletionSetProviderOption",

						vec![
							json!(Handle),

							super::super::Payload::FieldOf::Fn(&Payload, "optionId"),

							super::super::Payload::FieldOf::Fn(&Payload, "valueId"),
						],
					)
					.await)
				},

				"language:getRegistrationMetadata" => {
					Ok(crate::Environment::Language::LanguageFeatureProvider::Metadata::Registration::RegistrationMetadata::Fn(
						&RunTime.Environment,
					))
				},

				_ => return Err(format!("Method not found: {}", Command)),
			};

			Outcome
		})
		.await
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::ContractRegistryTrait as _,
	},
};
use serde::Serialize;
use serde_json::{Value, json};
use url::Url;

use crate::{
	Environment::Language::LanguageFeatureProvider::{
		FeatureMethods::Dispatch::{Forward, Resolve, Wire},
		ProviderLookup::Lookup::ProvideRawValue::Fn as ProvideRawValue,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
