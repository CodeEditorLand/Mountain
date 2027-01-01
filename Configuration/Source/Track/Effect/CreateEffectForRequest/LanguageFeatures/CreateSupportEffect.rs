//! # CreateEffectForRequest::LanguageFeatures::CreateSupportEffect: MainThread language-feature support effects
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles the Split MainThread language-feature methods that the
//!   `MainThread` domain delegates here: the file-data resolvers and the
//!   `provide*`/`prepare*` provider calls (including `provideNewSymbolNames`
//!   and `provideStructuralDiff`). The StockRenderer-owned `$unregister` and
//!   `$emit*` notifications are relayed only to the stock renderer and their
//!   former arms here are deleted.
//!
//! ## Limits
//!
//! - A wire with no handler returns `None`; a provider failure resolves to
//!   `Err(String)`.

/// Builds the effect for a Split MainThread language-feature support method
/// (the file-data resolvers and the `provide*`/`prepare*` calls), or returns
/// `None` when the method has no handler.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when a provider invocation fails; a
/// wire with no row returns `None` before an effect is built.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	let RequestIdentifier = if MethodName.starts_with("provide")

		|| MethodName.starts_with("prepare")

	{
		super::Support::Params::CancellationTokenOf::Fn(&Parameters)
	} else {
		None
	};

	let Outcome = match MethodName {
		// MainThreadLanguageFeaturesShape file-data resolvers: answer the
		// bytes the renderer embedded in the data-transfer DTO for the
		// in-flight paste/drop request (`[handle, requestId, dataId]` or a
		// named `{ requestId, dataId }` payload). Cocoon's Relay revives the
		// `{ buffer: <base64> }` reply into a workbench `VSBuffer`.
		"resolvePasteFileData" | "resolveDocumentOnDropFileData" => {
			effect!(run_time, {
				let (RequestID, DataID) = match &Parameters {
					Value::Array(Items) => {
						(
							Items.get(1).and_then(Value::as_u64),

							Items
								.get(2)
								.and_then(Value::as_str)
								.map(str::to_string),
						)
					},

					Value::Object(Object) => {
						(
							Object
								.get("requestId")
								.or_else(|| Object.get("requestID"))
								.and_then(Value::as_u64),

							Object
								.get("dataId")
								.or_else(|| Object.get("dataItemId"))
								.or_else(|| Object.get("id"))
								.and_then(Value::as_str)
								.map(str::to_string),
						)
					},

					_ => (None, None),
				};

				let (Some(RequestID), Some(DataID)) = (RequestID, DataID)

				else {
					return Err(
						"file-data resolver requires requestId and dataId"
							.to_string(),
					);
				};

				let _ = run_time;

				match crate::Environment::LanguageFeatureProvider::DataTransfer::Data::Resolve::Fn(
					RequestID,

					&DataID,
				) {
					Some(Bytes) => {
						Ok(json!({ "buffer": STANDARD.encode(Bytes) }))
					},

					None => Err(format!(
						"no file data for request {} id {}",

						RequestID, DataID
					)),
				}
			})
		},

		// ---- $provide* / $prepare* provider invocations ----
		"provideHover" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				// Vanilla `$provideHover(handle, resource, position, context,
				// token)` takes a `HoverContext`; forward the caller's object
				// (includeDeclaration/verbosity) and default to an empty one.
				let Context =
					match super::Support::Params::ArgOf::Fn(&Parameters, 3) {
						Value::Object(_) => {
							super::Support::Params::ArgOf::Fn(&Parameters, 3)
						},

						_ => json!({}),
					};

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::Hover,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Position::Fn(&Position_),

						Context,
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideCompletionItems" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Context =
					match super::Support::Params::ArgOf::Fn(&Parameters, 3) {
						Value::Object(_) => {
							super::Support::Params::ArgOf::Fn(&Parameters, 3)
						},

						_ => json!({ "triggerKind": 0 }),
					};

				let CancellationToken = Parameters
					.get(4)
					.cloned()
					.or_else(|| Parameters.get("cancellationToken").cloned())
					.or_else(|| Parameters.get("token").cloned())
					.unwrap_or(Value::Null);

				super::Support::Shapes::JSONOf::Fn(
					Resolve::CompletionItemsRaw::Fn(
						&run_time.Environment,

						URI,

						Position_,

						Context,

						CancellationToken,
					)
					.await,
				)
			})
		},

		"provideDefinition" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::Definition,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Position::Fn(&Position_),
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideReferences" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Context =
					match super::Support::Params::ArgOf::Fn(&Parameters, 3) {
						Value::Object(_) => {
							super::Support::Params::ArgOf::Fn(&Parameters, 3)
						},

						_ => json!({ "includeDeclaration": true }),
					};

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::References,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Position::Fn(&Position_),

						Context,
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideDocumentSymbols" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				super::Support::Shapes::JSONOf::Fn(
					run_time.Environment.ProvideDocumentSymbols(URI).await,
				)
			})
		},

		"provideWorkspaceSymbols" => {
			effect!(run_time, {
				let Query = match Parameters.get(1) {
					Some(Value::String(Text)) => Text.clone(),

					Some(Value::Object(Object)) => {
						ObjStr(&Value::Object(Object.clone()), "query")
							.to_string()
					},

					_ => {
						Parameters
							.get("query")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},
				};

				super::Support::Shapes::JSONOf::Fn(
					run_time.Environment.ProvideWorkSpaceSymbols(Query).await,
				)
			})
		},

		"provideCodeActions" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Range = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let Context = super::Support::Params::ArgOf::Fn(&Parameters, 3);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideCodeActions(URI, Range, Context)
						.await,
				)
			})
		},

		"provideCodeLenses" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				super::Support::Shapes::JSONOf::Fn(
					run_time.Environment.ProvideCodeLenses(URI).await,
				)
			})
		},

		"provideDocumentFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Options = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::DocumentFormatting,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Options,
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideDocumentRangeFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Range = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let Options = super::Support::Params::ArgOf::Fn(&Parameters, 3);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::DocumentRangeFormatting,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Range::Fn(&Range),

						Options,
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideDocumentRangesFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Ranges = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let Options = super::Support::Params::ArgOf::Fn(&Parameters, 3);

				let Outcome:Result<Option<Value>, _> =
					Forward::Request_Method::Fn(
						&run_time.Environment,

						ProviderType::DTOProviderType::DocumentRangeFormatting,

						&URI,

						"$provideDocumentRangesFormattingEdits",

						vec![
							json!({ "external": URI.to_string(), "$mid": 1 }),

							Wire::Ranges::Fn(&Ranges),

							Options,
						],
					)
					.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideOnTypeFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Character =
					super::Support::Params::ArgOf::Fn(&Parameters, 3)
						.as_str()
						.unwrap_or("")
						.to_string();

				let Options = super::Support::Params::ArgOf::Fn(&Parameters, 4);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::OnTypeFormatting,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Position::Fn(&Position_),

						json!(Character),

						Options,
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"providePasteEdits" => {
			effect!(run_time, {
				let RequestScoped =
					super::Support::Params::ArgOf::Fn(&Parameters, 1)
						.is_number();

				let ResourceIndex = match RequestScoped {
					true => 2usize,

					false => 1usize,
				};

				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ArgOf::Fn(
						&Parameters,

						ResourceIndex,
					),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Ranges = super::Support::Params::ArgOf::Fn(
					&Parameters,

					ResourceIndex + 1,
				);

				let DataTransfer = super::Support::Params::ArgOf::Fn(
					&Parameters,

					ResourceIndex + 2,
				);

				let Context = super::Support::Params::ArgOf::Fn(
					&Parameters,

					ResourceIndex + 3,
				);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvidePasteEdits(URI, Ranges, DataTransfer, Context)
						.await,
				)
			})
		},

		"provideSignatureHelp" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Context = super::Support::Params::ArgOf::Fn(&Parameters, 3);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideSignatureHelp(URI, Position_, Context)
						.await,
				)
			})
		},

		"provideDocumentHighlights" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideDocumentHighlights(URI, Position_)
						.await,
				)
			})
		},

		"provideMultiDocumentHighlights" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let OtherDocuments =
					super::Support::Params::ArgOf::Fn(&Parameters, 3);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideMultiDocumentHighlights(
							URI,

							Position_,

							OtherDocuments,
						)
						.await,
				)
			})
		},

		"provideDocumentLinks" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				super::Support::Shapes::JSONOf::Fn(
					run_time.Environment.ProvideDocumentLinks(URI).await,
				)
			})
		},

		"provideDocumentOnDropEdits" => {
			effect!(run_time, {
				let RequestScoped =
					super::Support::Params::ArgOf::Fn(&Parameters, 1)
						.is_number();

				let ResourceIndex = match RequestScoped {
					true => 2usize,

					false => 1usize,
				};

				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ArgOf::Fn(
						&Parameters,

						ResourceIndex,
					),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(
						&Parameters,

						ResourceIndex + 1,
					),
				);

				let DataTransfer = super::Support::Params::ArgOf::Fn(
					&Parameters,

					ResourceIndex + 2,
				);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideDocumentOnDropEdits(
							URI,

							Position_,

							DataTransfer,
						)
						.await,
				)
			})
		},

		"prepareDocumentPaste" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Ranges = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let DataTransfer =
					super::Support::Params::ArgOf::Fn(&Parameters, 3);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.PrepareDocumentPaste(URI, Ranges, DataTransfer)
						.await,
				)
			})
		},

		"provideRenameEdits" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let NewName = super::Support::Params::ArgOf::Fn(&Parameters, 3)
					.as_str()
					.unwrap_or("")
					.to_string();

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideRenameEdits(URI, Position_, NewName)
						.await,
				)
			})
		},

		"prepareRename" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				super::Support::Shapes::JSONOf::Fn(
					run_time.Environment.PrepareRename(URI, Position_).await,
				)
			})
		},

		"prepareCallHierarchy" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.PrepareCallHierarchy(URI, Position_)
						.await,
				)
			})
		},

		"prepareTypeHierarchy" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.PrepareTypeHierarchy(URI, Position_)
						.await,
				)
			})
		},

		"provideCallHierarchyIncomingCalls" => {
			effect!(run_time, {
				let Item =
					super::Support::Shapes::HierarchyItemOf::Fn(&Parameters);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideCallHierarchyIncomingCalls(Item)
						.await,
				)
			})
		},

		"provideCallHierarchyOutgoingCalls" => {
			effect!(run_time, {
				let Item =
					super::Support::Shapes::HierarchyItemOf::Fn(&Parameters);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideCallHierarchyOutgoingCalls(Item)
						.await,
				)
			})
		},

		"provideTypeHierarchySubtypes" => {
			effect!(run_time, {
				let Item =
					super::Support::Shapes::HierarchyItemOf::Fn(&Parameters);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideTypeHierarchySubtypes(Item)
						.await,
				)
			})
		},

		"provideTypeHierarchySupertypes" => {
			effect!(run_time, {
				let Item =
					super::Support::Shapes::HierarchyItemOf::Fn(&Parameters);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideTypeHierarchySupertypes(Item)
						.await,
				)
			})
		},

		"provideFoldingRanges" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				super::Support::Shapes::JSONOf::Fn(
					run_time.Environment.ProvideFoldingRanges(URI).await,
				)
			})
		},

		"provideSelectionRanges" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Positions = Parameters
					.get(2)
					.and_then(Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.map(super::Support::Shapes::PositionOf::Fn)
							.collect()
					})
					.unwrap_or_default();

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideSelectionRanges(URI, Positions)
						.await,
				)
			})
		},

		"provideSemanticTokensFull" | "provideDocumentSemanticTokens" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let PreviousResultID =
					super::Support::Params::PreviousResultIDOf::Fn(
						&Parameters,

						2,
					);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideSemanticTokensFullWithPrevious(
							URI,

							PreviousResultID,
						)
						.await,
				)
			})
		},

		"provideInlayHints" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Range = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				super::Support::Shapes::JSONOf::Fn(
					run_time.Environment.ProvideInlayHints(URI, Range).await,
				)
			})
		},

		"provideInlineCompletionItems" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Context = super::Support::Params::ArgOf::Fn(&Parameters, 3);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideInlineCompletionItems(URI, Position_, Context)
						.await,
				)
			})
		},

		"provideLinkedEditingRanges" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideLinkedEditingRanges(URI, Position_)
						.await,
				)
			})
		},

		"provideDocumentColors" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Outcome:Result<Option<Value>, _> =
					run_time.Environment.ProvideDocumentColors(URI).await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideColorPresentations" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let ColorInfo =
					super::Support::Params::ArgOf::Fn(&Parameters, 2);

				super::Support::Shapes::JSONOf::Fn(
					run_time
						.Environment
						.ProvideColorPresentations(URI, ColorInfo)
						.await,
				)
			})
		},

		"provideTypeDefinition" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::TypeDefinition,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Position::Fn(&Position_),
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideImplementation" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::Implementation,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Position::Fn(&Position_),
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideDeclaration" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,

					ProviderType::DTOProviderType::Declaration,

					&URI,

					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),

						Wire::Position::Fn(&Position_),
					],
				)
				.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideDocumentRangeSemanticTokens" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Range = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				// MainThread's range wire is `[handle, resource, range, token]`
				// and the compiled extHost range method takes no
				// previousResultId; only a named payload can carry the cached
				// renderer id here.
				let PreviousResultID = match &Parameters {
					Value::Object(_) => {
						super::Support::Params::PreviousResultIDOf::Fn(
							&Parameters,

							2,
						)
					},

					_ => None,
				};

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideDocumentRangeSemanticTokensWithPrevious(
						URI,

						Range,

						PreviousResultID,
					)
					.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideEvaluatableExpression" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Position_ = super::Support::Shapes::PositionOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 2),
				);

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideEvaluatableExpression(URI, Position_)
					.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideInlineValues" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Range = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let Context = super::Support::Params::ArgOf::Fn(&Parameters, 3);

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideInlineValues(URI, Range, Context)
					.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideNewSymbolNames" => {
			effect!(run_time, {
				let Some(URI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let Range = super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let TriggerKind =
					super::Support::Params::ArgOf::Fn(&Parameters, 3);

				let Handle = match &Parameters {
					Value::Array(_) => {
						Parameters.get(0).and_then(Value::as_u64).unwrap_or(0)

							as u32
					},

					Value::Object(_) => {
						Parameters
							.get("handle")
							.and_then(Value::as_u64)
							.unwrap_or(0) as u32
					},

					_ => 0,
				};

				if Handle > 0 {
					if let Ok(Supported) =
						crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadServices::SendSupportsAutomaticNewSymbolNamesTriggerKind::Fn(
							&run_time.Environment,

							Handle,
						)
						.await
					{crate::MainThreadWrite!(
						run_time
							.Environment
							.ApplicationState
							.Feature
							.MainThread
							.Services
							.NewSymbolNamesTriggerSupport, Insert(Handle.to_string(), Supported));
					}
				}

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideNewSymbolNames(URI, Range, TriggerKind)
					.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		"provideStructuralDiff" => {
			effect!(run_time, {
				let Some(OriginalURI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ResourceOf::Fn(&Parameters),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let OriginalVersion =
					super::Support::Params::ArgOf::Fn(&Parameters, 2);

				let Some(ModifiedURI) = super::Support::Shapes::URLOf::Fn(
					&super::Support::Params::ArgOf::Fn(&Parameters, 3),
				) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:LanguageFeatures",
						),
					);
				};

				let ModifiedVersion =
					super::Support::Params::ArgOf::Fn(&Parameters, 4);

				let Context = super::Support::Params::ArgOf::Fn(&Parameters, 5);

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideStructuralDiff(
						OriginalURI,

						OriginalVersion,

						ModifiedURI,

						ModifiedVersion,

						Context,
					)
					.await;

				super::Support::Shapes::JSONOf::Fn(Outcome)
			})
		},

		_ => None,
	};

	// Bind the wire cancellation token as the provider forward's request id.
	match (Outcome, RequestIdentifier) {
		(Some(Ok(Effect)), Some(Identifier)) => {
			Some(Ok({
				let Eliminated:MappedEffect = Box::new(
					move |run_time:Arc<ApplicationRunTime>| -> std::pin::Pin<
						Box<
							dyn std::future::Future<
									Output = Result<Value, String>,

								> + Send,

						>,

					> {
						let InnerFuture = Effect(run_time.clone());

						Box::pin(async move {
							run_time
								.Environment
								.WithRequestIdentifier(
									Some(Identifier),

									InnerFuture,
								)
								.await
						})
					},
				);

				Eliminated
			}))
		},

		(Outcome, _) => Outcome,
	}
}

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use Common::{
	Configuration::Provider::ConfigurationProvider as _,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Environment::LanguageFeatureProvider::{
		FeatureMethods::Dispatch::{Forward, Resolve, Wire},
		ProviderLookup::Lookup::ProvideRawValue::Fn as ProvideRawValue,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::Object::ObjStr::Fn as ObjStr,
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
};
