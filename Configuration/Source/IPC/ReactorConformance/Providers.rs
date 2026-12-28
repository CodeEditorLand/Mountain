//! # LibraryMountain::IPC::ReactorConformance::Providers: provider catalog and proactor checks
//!
//! ## Contract
//!
//! - With `ReactorProviders`, builds one behavioural suite named
//!   `"Providers::CatalogAndProactor"` for family `"Providers"`.
//! - `Providers::Catalog` checks derive the live provider catalog and pin the
//!   fact-derived counts (38 provider kinds, 73 registration wires, 36
//!   non-`ProviderType` protocols, 49 registration APIs with 49 mapped and 0
//!   unmapped, 7 structural gaps), the kind/protocol API mappings and the
//!   routing plan coverage when `Water_Generated` and `ReactorSchema` are
//!   compiled; without them only the base kind and wire counts are asserted.
//! - `Providers::KindProactor` and `Providers::ProtocolProactor` exercise a
//!   fresh `Proactor::Runtime::Runtime` with fake invokers on the shared
//!   conformance runtime: admission and delivery, structured pre-admission
//!   gaps, overload, timeout, cancellation, retry/degrade policy, fallback
//!   policy, metrics, ledger and completion-event routing.
//! - `Providers::SharedRuntime` checks the process-wide `Runtime::Shared()`
//!   singleton delivers through its proactor with monotonic counters.
//! - Without `ReactorProviders`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - These are behavioural checks of this crate's provider catalog and proactor
//!   only. They use fake invokers and no sidecar, Vine connection, Tauri
//!   application or live extension host; they do not claim VS Code provider
//!   semantics beyond the catalog mappings and proactor contracts asserted
//!   here.
//! - The shared process-wide runtime is exercised with monotonic counter bounds
//!   because other suites may run concurrently in the same process.
//! - Catalog count checks for protocol, API and gap coverage require both
//!   `Water_Generated` and `ReactorSchema`; the base kind/wire counts hold
//!   without them.

use Reactor::Conformance::Suite;

/// Builds the `Providers` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorProviders")]
	{
		Active::Fn()
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		super::State::Unsupported(
			"Providers::CatalogAndProactor",

			"Providers",

			"ReactorProviders",
		)
	}
}

#[cfg(feature = "ReactorProviders")]
mod Active {
	use std::{
		sync::{
			Arc,
			Mutex,
			atomic::{AtomicBool, AtomicUsize, Ordering},
		},
		time::Duration,
	};

	use Common::LanguageFeature::DTO::ProviderType;

	use Reactor::{
		Capability::Fallback,
		Conformance::Suite,
		Routing::{Fidelity, Policy, Route as RoutingRoute},
	};

	use serde_json::{Value, json};

	use tokio::sync::{Semaphore, broadcast};

	use crate::{
		Environment::Language::ReactorProviders::{
			Proactor::{
				Config::Config,
				Event::CompletionEvent,
				Invocation::{
					Invocation,
					Invoker,
					InvokerFuture,
					ProtocolInvocation,
					ProtocolInvoker,
				},
				Outcome::{Outcome, ProviderError, ProviderGap},
				Runtime::Runtime,
			},
			Protocols::Is_Protocol_Wire,
			Providers::{Catalog::Catalog, Gap::Gap},
		},
		IPC::ReactorConformance::{
			Runtime::Run as Shared_Run,
			State::Check::Fn as Verify,
		},
	};

	const Family:&str = "Providers";

	const Catalog_Surface:&str = "Providers::Catalog";

	const Kind_Surface:&str = "Providers::KindProactor";

	const Protocol_Surface:&str = "Providers::ProtocolProactor";

	const Shared_Surface:&str = "Providers::SharedRuntime";

	/// Builds one provider-kind invocation for a derived method.
	fn Kind_Invocation(Kind:ProviderType::Enum, Method:&str) -> Invocation {
		Invocation {
			kind:Kind,

			method:Method.to_string(),

			sidecar:"cocoon-main".to_string(),

			handle:7,

			arguments:vec![json!(7), json!("file:///workspace/main.rs")],

			request_id:None,
		}
	}

	/// Builds one protocol invocation for a catalogued protocol/method pair.
	fn Protocol_Invocation(Protocol:&str, Method:&str) -> ProtocolInvocation {
		ProtocolInvocation {
			protocol:Protocol.to_string(),

			method:Method.to_string(),

			sidecar:"cocoon-main".to_string(),

			arguments:json!(["github"]),

			request_id:None,
		}
	}

	/// Invoker returning `Value` immediately.
	fn Immediate_Invoker(Value:Value) -> Invoker {
		Arc::new(move |_invocation:Invocation| -> InvokerFuture {
			let Value = Value.clone();

			Box::pin(async move { Ok(Value) })
		})
	}

	/// Poll `Condition` with short sleeps for a bounded number of iterations.
	async fn Eventually(mut Condition:impl FnMut() -> bool) {
		for _ in 0..2000 {
			if Condition() {
				return;
			}

			tokio::time::sleep(Duration::from_millis(1)).await;
		}

		panic!("condition did not hold within the bounded wait");
	}

	/// Awaits the next broadcast completion event within a generous deadline.
	async fn Next_Event(
		Receiver:&mut broadcast::Receiver<CompletionEvent>,
	) -> CompletionEvent {
		tokio::time::timeout(Duration::from_secs(5), Receiver.recv())
			.await
			.expect("completion event within deadline")
			.expect("completion channel still open")
	}

	/// Sets a flag when the provider future is dropped.
	struct DropFlag(Arc<AtomicBool>);

	impl Drop for DropFlag {
		fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
	}

	/// Pending invoker that signals `Started`, flags its drop and never
	/// settles.
	fn Pending_Invoker(
		Dropped:Arc<AtomicBool>,

		Started:Arc<Semaphore>,
	) -> Invoker {
		Arc::new(move |_invocation:Invocation| -> InvokerFuture {
			let Dropped = Dropped.clone();

			let Started = Started.clone();

			Box::pin(async move {
				let _Guard = DropFlag(Dropped);

				Started.add_permits(1);

				std::future::pending::<Result<Value, ProviderError>>().await
			})
		})
	}

	/// Pending protocol invoker that flags its drop and never settles.
	fn Pending_Protocol_Invoker(Dropped:Arc<AtomicBool>) -> ProtocolInvoker {
		Arc::new(move |_invocation:ProtocolInvocation| -> InvokerFuture {
			let Dropped = Dropped.clone();

			Box::pin(async move {
				let _Guard = DropFlag(Dropped);

				std::future::pending::<Result<Value, ProviderError>>().await
			})
		})
	}

	/// Builds the `Providers` behavioural suite.
	pub fn Fn() -> Suite {
		Suite::new(
			"Providers::CatalogAndProactor",

			Family,

			vec![
				Verify("catalog-counts", Catalog_Surface, Family, || {
					let Catalog = Catalog::Current();

					assert!(std::ptr::eq(Catalog, Catalog::Current()));

					let Summary = Catalog.summary();

					assert!(std::ptr::eq(Summary, Catalog.summary()));

					// Track-table facts plus the manifest-validated relay kind
					// hold in every feature combination.
					assert_eq!(Summary.provider_kinds, 38);

					assert_eq!(Summary.registration_wires, 73);

					assert_eq!(
						Catalog.descriptors().len(),

						Summary.provider_kinds
					);

					// Full fact-derived coverage requires both generated
					// Water tables and the embedded Rest schema facts.
					#[cfg(all(
						feature = "Water_Generated",
						feature = "ReactorSchema"
					))]
					{
						assert_eq!(Summary.protocols, 36);

						assert_eq!(
							Summary.protocols_with_provider_callback,
							33
						);

						assert_eq!(Summary.registration_apis, 49);

						assert_eq!(Summary.apis_mapped, 49);

						assert_eq!(Summary.apis_kind_mapped, 33);

						assert_eq!(Summary.apis_protocol_mapped, 16);

						assert_eq!(Summary.apis_unmapped, 0);

						assert_eq!(Summary.apis_with_water_surface, 49);

						assert_eq!(Summary.kinds_with_invocation, 36);

						assert_eq!(Summary.kinds_with_feature_surface, 36);

						assert_eq!(Summary.kinds_in_schema, 33);

						assert_eq!(Summary.water_invocations, 42);

						assert_eq!(Summary.water_registrations, 35);

						assert_eq!(Summary.gap_count(), 7);
					}
				}),
				Verify(
					"catalog-structural-gaps",
					Catalog_Surface,
					Family,
					|| {
						let Summary = Catalog::Current().summary();

						assert_eq!(Summary.gap_count(), Summary.gaps.len());

						assert!(
							Summary
								.gaps
								.windows(2)
								.all(|Pair| Pair[0] <= Pair[1]),
							"catalog gaps must be sorted"
						);

						#[cfg(all(
							feature = "Water_Generated",
							feature = "ReactorSchema"
						))]
						{
							assert_eq!(Summary.gap_count(), 7);

							assert!(
								Summary
									.gaps
									.windows(2)
									.all(|Pair| Pair[0] < Pair[1]),
								"catalog gaps must be distinct"
							);

							let mut API_Gaps = 0usize;

							let mut Missing_Invocation:Vec<String> = Vec::new();

							let mut Missing_Feature:Vec<String> = Vec::new();

							let mut Schema_Gaps:Vec<(String, String)> =
								Vec::new();

							for Gap in &Summary.gaps {
								match Gap {
									Gap::APIWithoutProviderKind { .. } => {
										API_Gaps += 1;
									},

									Gap::ProviderKindWithoutInvocation {
										kind,
									} => {
										Missing_Invocation.push(kind.clone());
									},

									Gap::ProviderKindWithoutFeatureSurface {
										kind,
									} => {
										Missing_Feature.push(kind.clone());
									},

									Gap::FeatureSurfaceNotInSchema {
										kind,
										surface,
									} => {
										Schema_Gaps
											.push((kind.clone(), surface.clone()));
									},

									Gap::InvocationNotListedInWater { .. }
									| Gap::RegistrationWireNotListedInWater {
										..
									} => {
										panic!(
											"unexpected catalog gap {Gap:?}"
										);
									},
								}
							}

							assert_eq!(
								API_Gaps, 0,
								"every API maps to a provider"
							);

							assert_eq!(
								Missing_Invocation,
								vec![
									"InlineEdit".to_string(),
									"MappedEdits".to_string()
								]
							);

							assert_eq!(
								Missing_Feature,

								vec![
									"InlineEdit".to_string(),

									"MappedEdits".to_string()
								]
							);

							assert_eq!(Schema_Gaps.len(), 3);

							assert!(
								Schema_Gaps.iter().any(|(Kind, Surface)| {
									Kind == "NewSymbolNames"
										&& Surface
											== "VSCodeAPI/languages/\
												registerNewSymbolNamesProvider"
								}),

								"NewSymbolNames must be the pinned schema gap"
							);

							for (Kind, Surface) in &Schema_Gaps {
								assert!(!Kind.is_empty());

								assert!(
									Surface.starts_with("VSCodeAPI/"),

									"schema gap surface {Surface} is not a tile"
								);
							}

							assert!(
								!Summary
									.has_gap(&Gap::APIWithoutProviderKind {
									api:
										"lm.registerMcpServerDefinitionProvider"
											.to_string(),
								})
							);

							assert!(Summary.has_gap(
								&Gap::ProviderKindWithoutInvocation {
									kind:"InlineEdit".to_string(),
								}
							));

							assert!(Summary.has_gap(
								&Gap::ProviderKindWithoutFeatureSurface {
									kind:"MappedEdits".to_string(),
								}
							));

							assert!(
								Summary.has_gap(
									&Gap::FeatureSurfaceNotInSchema {
										kind:"NewSymbolNames".to_string(),

										surface:"VSCodeAPI/languages/\
											registerNewSymbolNamesProvider"
											.to_string(),
									}
								)
							);
						}
					},
				),

				Verify(
					"catalog-kind-mappings",

					Catalog_Surface,

					Family,

					|| {
						let Catalog = Catalog::Current();

						let Summary = Catalog.summary();

						// Descriptors are unique by kind and expose a
						// consistent derived shape.
						let mut Seen_Kinds:std::collections::BTreeSet<u8> =
							std::collections::BTreeSet::new();

						for Descriptor in Catalog.descriptors() {
							assert!(Seen_Kinds.insert(Descriptor.kind as u8));

							assert!(
								Catalog
									.descriptor(Descriptor.kind)
									.is_some_and(|Found| {
										std::ptr::eq(Found, Descriptor)
									})
							);

							assert!(!Descriptor.label.is_empty());

							assert!(
								!Descriptor.registration_wires.is_empty(),

								"{} must list its registration wires",

								Descriptor.label
							);

							assert_eq!(
								Descriptor.primary_invocation,

								Descriptor.invocation_methods.first().copied()
							);

							assert_eq!(
								Descriptor.has_invocation(),

								Descriptor.primary_invocation.is_some()
							);

							assert!(
								Descriptor.water_invocations.len()
									<= Descriptor.invocation_methods.len()
							);

							match Descriptor.feature_surface {
								Some(Surface) => {
									let Expected_Key = Surface
										.strip_prefix("VSCodeAPI/")
										.expect("feature surface prefix")
										.replacen('/', ".", 1);

									assert_eq!(
										Descriptor.api_key.as_deref(),

										Some(Expected_Key.as_str())
									);
								},

								None => {
									assert!(Descriptor.api_key.is_none());

									assert!(!Descriptor.schema_present);
								},
							}
						}

						#[cfg(all(
							feature = "Water_Generated",
							feature = "ReactorSchema"
						))]
						{
							let Hover = Catalog
								.descriptor(ProviderType::Enum::Hover)
								.expect("hover descriptor");

							assert_eq!(
								Hover.primary_invocation,
								Some("$provideHover")
							);

							assert_eq!(
								Hover.feature_surface,
								Some(
									"VSCodeAPI/languages/registerHoverProvider"
								)
							);

							assert_eq!(
								Hover.api_key.as_deref(),
								Some("languages.registerHoverProvider")
							);

							assert!(Hover.schema_present);

							assert!(Hover.gaps.is_empty());

							assert!(Hover.registration_wires.iter().any(
								|Wire| {
									Wire.wire == "registerHoverProvider"
										&& Wire.table
											== "MainThreadLanguageFeaturesShape"
										&& Wire.water_surface.as_deref()
											== Some(
												"ExtHostRPC/\
											 MainThreadLanguageFeaturesShape/\
											 $registerHoverProvider",
											)
								}
							));

							assert!(Hover.registration_wires.iter().any(
								|Wire| {
									Wire.wire == "register_hover_provider"
										&& Wire.table == "LegacyNotification"
										&& Wire.water_surface.is_none()
								}
							));

							assert_eq!(
								Hover.water_invocations,
								vec![
									"ExtHostRPC/ExtHostLanguageFeaturesShape/\
									 $provideHover"
										.to_string()
								]
							);

							let Completion = Catalog
								.descriptor(ProviderType::Enum::Completion)
								.expect("completion descriptor");

							assert_eq!(
								Completion.primary_invocation,

								Some("$provideCompletionItems")
							);

							assert_eq!(
								Completion.api_key.as_deref(),

								Some(
									"languages.registerCompletionItemProvider"
								)
							);

							let Semantic = Catalog
								.descriptor(ProviderType::Enum::SemanticTokens)
								.expect("semantic tokens descriptor");

							assert_eq!(
								Semantic.primary_invocation,

								Some("$provideDocumentSemanticTokens")
							);

							let Range = Catalog
								.descriptor(
									ProviderType::Enum::
										DocumentRangeSemanticTokens,
								)
								.expect("range semantic tokens descriptor");

							assert_eq!(
								Range.primary_invocation,

								Some("$provideDocumentRangeSemanticTokens")
							);

							let Call = Catalog
								.descriptor(ProviderType::Enum::CallHierarchy)
								.expect("call hierarchy descriptor");

							assert!(Call.primary_invocation.is_some());

							assert!(
								Call.invocation_methods
									.contains(&"$prepareCallHierarchy")
							);

							assert!(Call.invocation_methods.contains(
								&"$provideCallHierarchyIncomingCalls"
							));

							assert_eq!(
								Call.feature_surface,

								Some(
									"VSCodeAPI/languages/\
									 registerCallHierarchyProvider"
								)
							);

							assert!(!Call.gaps.contains(
								&Gap::ProviderKindWithoutFeatureSurface {
									kind:"CallHierarchy".to_string(),
								}
							));

							let Type_Hierarchy = Catalog
								.descriptor(ProviderType::Enum::TypeHierarchy)
								.expect("type hierarchy descriptor");

							assert_eq!(
								Type_Hierarchy.feature_surface,

								Some(
									"VSCodeAPI/languages/\
									 registerTypeHierarchyProvider"
								)
							);

							let Inline = Catalog
								.descriptor(ProviderType::Enum::InlineEdit)
								.expect("inline edit descriptor");

							assert!(Inline.primary_invocation.is_none());

							assert!(!Inline.has_invocation());

							assert!(Inline.gaps.contains(
								&Gap::ProviderKindWithoutInvocation {
									kind:"InlineEdit".to_string(),
								}
							));

							let Mapped = Catalog
								.descriptor(ProviderType::Enum::MappedEdits)
								.expect("mapped edits descriptor");

							assert!(Mapped.primary_invocation.is_none());

							assert!(Mapped.gaps.contains(
								&Gap::ProviderKindWithoutInvocation {
									kind:"MappedEdits".to_string(),
								}
							));

							let Decoration = Catalog
								.descriptor(ProviderType::Enum::FileDecoration)
								.expect("file decoration descriptor");

							assert_eq!(
								Decoration.primary_invocation,

								Some("$provideFileDecoration")
							);

							assert!(Decoration.has_invocation());

							assert_eq!(
								Decoration.feature_surface,

								Some(
									"VSCodeAPI/window/\
									 registerFileDecorationProvider"
								)
							);

							assert!(Decoration.gaps.is_empty());

							let Hover_API = Catalog
								.api("languages.registerHoverProvider")
								.expect("hover API row");

							assert_eq!(
								Hover_API.provider_kind,

								Some(ProviderType::Enum::Hover)
							);

							assert_eq!(
								Hover_API.invocation_method,

								Some("$provideHover")
							);

							assert_eq!(
								Hover_API.feature_surface,

								Some(
									"VSCodeAPI/languages/registerHoverProvider"
								)
							);

							assert!(Hover_API.gaps.is_empty());

							assert_eq!(Hover_API.source, "vscode-api");

							let Workspace_Symbol = Catalog
								.api(
									"languages.registerWorkspaceSymbolProvider",
								)
								.expect("workspace symbol API row");

							assert_eq!(
								Workspace_Symbol.provider_kind,

								Some(ProviderType::Enum::WorkspaceSymbol)
							);

							assert_eq!(
								Workspace_Symbol.feature_surface,

								Some(
									"VSCodeAPI/languages/\
									 registerWorkspaceSymbolProvider"
								)
							);

							assert_eq!(Workspace_Symbol.protocol, None);

							let MCP = Catalog
								.api("lm.registerMcpServerDefinitionProvider")
								.expect("MCP API row");

							assert_eq!(MCP.provider_kind, None);

							assert_eq!(
								MCP.protocol.as_deref(),

								Some("ExtHostMcp")
							);

							assert!(MCP.gaps.is_empty());

							let Range_Formatting = Catalog
								.api(
									"languages.\
									 registerDocumentRangeFormattingEditProvider",
								)
								.expect("range formatting API row");

							assert_eq!(
								Range_Formatting.provider_kind,

								Some(
									ProviderType::Enum::DocumentRangeFormatting
								)
							);

							assert_eq!(Range_Formatting.protocol, None);

							assert_eq!(
								Range_Formatting.invocation_method,

								Some("$provideDocumentRangeFormattingEdits")
							);

							assert_eq!(
								Range_Formatting.feature_surface,

								Some(
									"VSCodeAPI/languages/\
									 registerDocumentRangeFormattingEditProvider"
								)
							);

							assert_eq!(
								Range_Formatting.water_surface,

								Some(
									"VSCodeAPI/languages/\
									 registerDocumentRangeFormattingEditProvider"
								)
							);

							assert!(Range_Formatting.gaps.is_empty());

							// Every API row maps to exactly one kind or one
							// protocol, with unique sorted keys.
							let mut API_Keys:Vec<&str> = Vec::new();

							let mut Kind_Mapped = 0usize;

							let mut Protocol_Mapped = 0usize;

							for API in Catalog.apis() {
								API_Keys.push(API.key.as_str());

								assert_eq!(
									API.key,

									format!("{}.{}", API.namespace, API.name)
								);

								assert!(
									API.provider_kind.is_some()
										^ API.protocol.is_some(),

									"{} must map to exactly one provider kind or \
									 protocol",
									API.key
								);

								assert!(API.gaps.is_empty());

								assert!(
									API.water_surface.is_some(),

									"{} must have a Water surface",

									API.key
								);

								if let Some(Kind) = API.provider_kind {
									Kind_Mapped += 1;

									let Descriptor = Catalog
										.descriptor(Kind)
										.expect("mapped kind descriptor");

									assert_eq!(
										API.feature_surface,

										Descriptor.feature_surface
									);

									assert_eq!(
										API.invocation_method,

										Descriptor.primary_invocation
									);
								}

								if let Some(Protocol) = &API.protocol {
									Protocol_Mapped += 1;

									assert!(
										Catalog.protocol(Protocol).is_some(),

										"{} maps to missing protocol {Protocol}",

										API.key
									);
								}
							}

							assert_eq!(API_Keys.len(), 49);

							assert_eq!(Kind_Mapped, 33);

							assert_eq!(Protocol_Mapped, 16);

							assert_eq!(Kind_Mapped + Protocol_Mapped, 49);

							assert!(
								API_Keys
									.windows(2)
									.all(|Pair| Pair[0] < Pair[1]),

								"API rows must be sorted by unique key"
							);

							assert_eq!(
								Summary.kinds_with_invocation,

								Catalog
									.descriptors()
									.iter()
									.filter(|Descriptor| {
										Descriptor.has_invocation()
									})
									.count()
							);

							assert_eq!(
								Summary.kinds_with_feature_surface,

								Catalog
									.descriptors()
									.iter()
									.filter(|Descriptor| {
										Descriptor.feature_surface.is_some()
									})
									.count()
							);
						}
					},
				),

				Verify(
					"catalog-plan-coverage",

					Catalog_Surface,

					Family,

					|| {
						let Catalog = Catalog::Current();

						assert_eq!(Catalog.descriptors().len(), 38);

						#[cfg(all(
							feature = "Water_Generated",
							feature = "ReactorSchema"
						))]
						{
							let Summary = Catalog.summary();

							assert_eq!(Summary.capability_coverage.total, 38);

							assert_eq!(
								Summary.capability_coverage.available,
								36
							);

							assert_eq!(Summary.capability_coverage.missing, 2);

							assert_eq!(Summary.capability_coverage.legacy, 2);

							assert_eq!(Summary.capability_coverage.degraded, 0);

							assert_eq!(
								Summary.capability_coverage.unavailable,
								0
							);

							assert_eq!(Summary.capability_coverage.fallback, 2);

							assert_eq!(Summary.compatible.total, 38);

							assert_eq!(Summary.compatible.unverified, 36);

							assert_eq!(Summary.compatible.gaps, 2);

							assert_eq!(Summary.parity.gaps, 38);

							let Compatible = Catalog.resolve(
								"$provideHover",
								&Policy::Compatible(),
							);

							assert!(!Compatible.is_gap());

							assert_eq!(
								Compatible.route,
								Some(RoutingRoute::Native)
							);

							let Strict = Catalog
								.resolve("$provideHover", &Policy::Parity());

							assert!(
								Strict.is_gap(),
								"unverified provider routes must never claim strict \
								 parity"
							);

							let Missing = Catalog.resolve(
								"reactor-conformance-providers.not-a-surface",
								&Policy::Compatible(),
							);

							assert!(Missing.is_gap());

							assert_eq!(Missing.route, None);

							assert!(!Missing.reason.is_empty());
						}
					},
				),
				Verify(
					"catalog-protocol-mappings",
					Catalog_Surface,
					Family,
					|| {
						let Catalog = Catalog::Current();

						let Summary = Catalog.summary();

						assert_eq!(
							Catalog.protocols().len(),
							Summary.protocols
						);

						assert!(
							Catalog
								.protocol("ExtHostLanguageFeatures")
								.is_none()
						);

						let mut Protocol_Keys:Vec<&str> = Vec::new();

						for Protocol in Catalog.protocols() {
							Protocol_Keys.push(Protocol.key.as_str());

							assert!(
								Protocol.key.starts_with("ExtHost"),
								"protocol key {} is not an ExtHost target",
								Protocol.key
							);

							assert!(
								Protocol.shape.ends_with("Shape"),
								"protocol shape {} is not a Shape",
								Protocol.shape
							);

							assert_eq!(
								Protocol.has_provider_callback(),
								!Protocol.provider_callbacks.is_empty()
							);

							let mut Method_Names:Vec<&str> = Vec::new();

							for Method in &Protocol.methods {
								Method_Names.push(Method.name.as_str());

								assert!(
									Method.name.starts_with('$'),
									"protocol method {} lacks $",
									Method.name
								);

								let Suffix = Method
									.name
									.strip_prefix('$')
									.unwrap_or(&Method.name);

								assert_eq!(
									Method.wire,
									format!("{}${}", Protocol.key, Suffix)
								);

								assert!(
									Is_Protocol_Wire(&Method.wire),
									"{} must be detected as a protocol wire",
									Method.wire
								);
							}

							assert!(
								Method_Names
									.windows(2)
									.all(|Pair| Pair[0] < Pair[1]),
								"{} methods must be sorted and unique",
								Protocol.key
							);

							let mut Callback_Names:Vec<&str> = Vec::new();

							for Callback in &Protocol.provider_callbacks {
								Callback_Names.push(Callback.as_str());

								assert!(
									Protocol.has_method(Callback),
									"{} callback {Callback} is not a method",
									Protocol.key
								);
							}

							assert!(
								Callback_Names
									.windows(2)
									.all(|Pair| Pair[0] < Pair[1]),
								"{} callbacks must be sorted and unique",
								Protocol.key
							);

							assert!(
								!Is_Protocol_Wire(&format!(
									"{}$$reactorConformanceMissing",
									Protocol.key
								)),
								"{} must reject a missing method",
								Protocol.key
							);
						}

						assert!(
							Protocol_Keys
								.windows(2)
								.all(|Pair| Pair[0] < Pair[1]),
							"protocol keys must be sorted and unique"
						);

						for (Wire, Expected) in [
							("ExtHostAuthentication$getSession", true),
							(
								"ExtHostAuthentication$registerXaaAuthProvider",
								true,
							),
							("ExtHostComments$provideCommentingRanges", true),
							(
								"ExtHostChatProvider$\
								 provideLanguageModelChatInfo",
								true,
							),
							("ExtHostLanguageModelTools$invokeTool", true),
							("ExtHostEmbeddings$provideEmbeddings", true),
							("ExtHostAiSettingsSearch$startSearch", true),
							("ExtHostAuthentication$notARealMethod", false),
							("ExtHostNotAProtocol$getSession", false),
							("no-dollar-sign", false),
							("$getSession", false),
							("ExtHostAuthentication$", false),
						] {
							assert_eq!(
								Is_Protocol_Wire(Wire),

								Expected,

								"Is_Protocol_Wire({Wire})"
							);
						}

						#[cfg(all(
							feature = "Water_Generated",
							feature = "ReactorSchema"
						))]
						{
							assert_eq!(Summary.protocols, 36);

							assert_eq!(
								Summary.protocols_with_provider_callback,
								33
							);

							assert_eq!(Summary.apis_protocol_mapped, 16);

							let Authentication = Catalog
								.protocol("ExtHostAuthentication")
								.expect("authentication protocol");

							assert_eq!(
								Authentication.shape,
								"ExtHostAuthenticationShape"
							);

							for Method in [
								"$getSession",
								"$getAccounts",
								"$getSessions",
								"$createSession",
								"$removeSession",
								"$getSessionsFromChallenges",
								"$createSessionFromChallenges",
								"$registerDynamicAuthProvider",
								"$registerXaaAuthProvider",
							] {
								assert!(
									Authentication.has_method(Method),

									"missing {Method}"
								);
							}

							let Get_Session = Authentication
								.method("$getSession")
								.expect("getSession method");

							assert_eq!(
								Get_Session.wire,

								"ExtHostAuthentication$getSession"
							);

							assert!(Get_Session.request);

							assert!(
								Authentication.provider_callbacks.contains(
									&"$registerDynamicAuthProvider".to_string()
								)
							);

							let Comments = Catalog
								.protocol("ExtHostComments")
								.expect("comments protocol");

							assert_eq!(
								Comments.wire("$provideCommentingRanges"),

								Some("ExtHostComments$provideCommentingRanges")
							);

							let Chat = Catalog
								.protocol("ExtHostChatProvider")
								.expect("chat provider protocol");

							assert_eq!(
								Chat.shape,

								"ExtHostLanguageModelsShape"
							);

							assert!(
								Chat.has_method(
									"$provideLanguageModelChatInfo"
								)
							);

							assert!(Chat.has_method("$isFileIgnored"));

							let Tools = Catalog
								.protocol("ExtHostLanguageModelTools")
								.expect("language model tools protocol");

							assert!(Tools.has_method("$invokeTool"));

							let Embeddings = Catalog
								.protocol("ExtHostEmbeddings")
								.expect("embeddings protocol");

							assert!(
								Embeddings.has_method("$provideEmbeddings")
							);

							let AI = Catalog
								.protocol("ExtHostAiEmbeddingVector")
								.expect("AI embedding vector protocol");

							assert!(AI.has_method("$provideAiEmbeddingVector"));

							let Expected_Protocols = [
								(
									"authentication.\
									 registerAuthenticationProvider",
									"ExtHostAuthentication",
								),
								(
									"debug.\
									 registerDebugConfigurationProvider",
									"ExtHostDebugService",
								),
								(
									"lm.registerLanguageModelChatProvider",

									"ExtHostChatProvider",
								),
								(
									"lm.registerMcpServerDefinitionProvider",

									"ExtHostMcp",
								),
								(
									"notebooks.\
									 registerNotebookCellStatusBarItemProvider",
									"ExtHostNotebook",
								),
								("tasks.registerTaskProvider", "ExtHostTask"),
								(
									"window.registerCustomEditorProvider",

									"ExtHostCustomEditors",
								),
								(
									"window.registerTerminalLinkProvider",

									"ExtHostTerminalService",
								),
								(
									"window.registerTerminalProfileProvider",

									"ExtHostTerminalService",
								),
								(
									"window.registerTreeDataProvider",

									"ExtHostTreeViews",
								),
								(
									"window.registerWebviewViewProvider",

									"ExtHostWebviewViews",
								),
								(
									"workspace.registerFileSystemProvider",

									"ExtHostFileSystem",
								),
								(
									"workspace.registerTaskProvider",

									"ExtHostTask",
								),
								(
									"workspace.\
									 registerTextDocumentContentProvider",
									"ExtHostDocumentContentProviders",
								),
								(
									"workspace.registerTimelineProvider",

									"ExtHostTimeline",
								),
								(
									"workspace.\
									 registerWorkspaceTimelineProvider",
									"ExtHostTimeline",
								),
							];

							assert_eq!(Expected_Protocols.len(), 16);

							for (Key, Protocol) in Expected_Protocols {
								let API =
									Catalog.api(Key).unwrap_or_else(|| {
										panic!("missing registration API {Key}")
									});

								assert_eq!(
									API.provider_kind, None,

									"{Key} must not invent a kind"
								);

								assert_eq!(
									API.protocol.as_deref(),

									Some(Protocol),

									"{Key}"
								);

								assert!(
									API.gaps.is_empty(),

									"{Key} must have no API gap"
								);

								assert!(
									Catalog.protocol(Protocol).is_some(),

									"{Key} protocol {Protocol} must be in the catalog"
								);
							}

							// `FileDecoration` is derived as a relay-only
							// provider kind from the manifest reverse request
							// `$provideFileDecoration`, so its registration API
							// maps to the kind instead of the protocol.
							let Decoration_API = Catalog
								.api("window.registerFileDecorationProvider")
								.expect("file decoration API row");

							assert_eq!(
								Decoration_API.provider_kind,

								Some(ProviderType::Enum::FileDecoration)
							);

							assert_eq!(Decoration_API.protocol, None);

							assert_eq!(
								Decoration_API.invocation_method,

								Some("$provideFileDecoration")
							);

							assert_eq!(
								Decoration_API.feature_surface,

								Some(
									"VSCodeAPI/window/\
									 registerFileDecorationProvider"
								)
							);

							assert!(Decoration_API.gaps.is_empty());
						}
					},
				),

				Verify(
					"kind-admission-and-delivery",

					Kind_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Runtime = Runtime::New(Config::default());

							let Seen = Arc::new(Mutex::new(None::<Invocation>));

							let Calls = Arc::new(AtomicUsize::new(0));

							let Invoker:Invoker = {
								let Seen = Seen.clone();

								let Calls = Calls.clone();

								Arc::new(
									move |Invocation:Invocation| -> InvokerFuture {
										let Seen = Seen.clone();

										let Calls = Calls.clone();

										Box::pin(async move {
											Calls.fetch_add(1, Ordering::SeqCst);

											*Seen.lock().unwrap_or_else(Hosted::Poison::Recover::Fn) =
												Some(Invocation);

											Ok(json!({ "hover":[] }))
										})
									},
								)
							};

							let Request = Kind_Invocation(
								ProviderType::Enum::Hover,

								"$provideHover",
							);

							let Settled = Runtime
								.Invoke(Request.clone(), Invoker.clone())
								.await;

							assert_eq!(
								Settled,

								Outcome::Delivered(json!({ "hover":[] }))
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 1);

							let Recorded = Seen
								.lock()
								.unwrap_or_else(Hosted::Poison::Recover::Fn)
								.clone()
								.expect("invocation recorded");

							assert_eq!(Recorded, Request);

							assert_eq!(
								Recorded.kind,

								ProviderType::Enum::Hover
							);

							assert_eq!(Recorded.method, "$provideHover");

							assert_eq!(Recorded.sidecar, "cocoon-main");

							assert_eq!(Recorded.handle, 7);

							assert_eq!(
								Recorded.arguments,

								vec![
									json!(7),

									json!("file:///workspace/main.rs")
								]
							);

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								let Ledger = Runtime.Ledger_Report();

								Metrics.delivered == 1
									&& Metrics.operations.completed == 1
									&& Metrics.operations.active == 0
									&& Ledger.total == 1
									&& Ledger.delivered == 1
							})
							.await;

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.delivered, 1);

							assert_eq!(Metrics.failed, 0);

							assert_eq!(Metrics.degraded, 0);

							assert_eq!(Metrics.gaps, 0);

							assert_eq!(Metrics.timed_out, 0);

							assert_eq!(Metrics.cancelled, 0);

							assert_eq!(Metrics.overloaded, 0);

							assert_eq!(Metrics.closed, 0);

							assert_eq!(Metrics.fallbacks, 0);

							assert_eq!(Metrics.operations.submitted, 1);

							assert_eq!(Metrics.operations.completed, 1);

							assert_eq!(Metrics.operations.active, 0);

							assert_eq!(Runtime.In_Flight(), 0);

							assert_eq!(Runtime.Max_In_Flight(), 16);

							assert_eq!(Runtime.Config().max_in_flight, 16);

							let Ledger = Runtime.Ledger_Report();

							assert_eq!(Ledger.total, 1);

							assert_eq!(Ledger.delivered, 1);

							assert_eq!(Ledger.failed, 0);

							assert_eq!(Ledger.degraded, 0);

							assert_eq!(Ledger.gaps, 0);

							let Stats = Ledger
								.surfaces
								.iter()
								.find(|(Name, _)| Name == "$provideHover")
								.map(|(_, Stats)| Stats.clone())
								.expect("ledger surface for $provideHover");

							assert_eq!(Stats.observations, 1);

							assert_eq!(Stats.delivered, 1);

							assert_eq!(Stats.failed, 0);

							assert_eq!(Stats.degraded, 0);

							assert_eq!(Stats.gaps, 0);

							assert_eq!(
								Stats.best_fidelity,

								Fidelity::Unverified
							);

							// A real JSON null reply is Delivered, not a gap.
							let Null_Settled = Runtime
								.Invoke(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Immediate_Invoker(Value::Null),
								)
								.await;

							assert_eq!(
								Null_Settled,

								Outcome::Delivered(Value::Null)
							);

							assert!(Null_Settled.Is_Delivered());

							assert!(matches!(
								Null_Settled.Into_Result(),

								Ok(Value::Null)
							));

							Eventually(|| Runtime.Metrics().delivered == 2)
								.await;
						});
					},
				),

				Verify(
					"kind-admission-gaps-are-structured",

					Kind_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Calls = Arc::new(AtomicUsize::new(0));

							let Counting:Invoker = {
								let Calls = Calls.clone();

								Arc::new(
									move |_invocation:Invocation| -> InvokerFuture {
										let Calls = Calls.clone();

										Box::pin(async move {
											Calls.fetch_add(1, Ordering::SeqCst);

											Ok(json!("delegated"))
										})
									},
								)
							};

							let Unavailable = Runtime::New(
								Config::default()
									.With_Fallback(Fallback::Unavailable),
							);

							let Empty_Method =
								Kind_Invocation(ProviderType::Enum::Hover, "");

							assert_eq!(
								Unavailable
									.Invoke(Empty_Method, Counting.clone())
									.await,

								Outcome::Gap(ProviderGap::InvalidRequest {
									reason:"empty invocation method"
										.to_string(),
								})
							);

							let mut Missing_Sidecar = Kind_Invocation(
								ProviderType::Enum::Hover,

								"$provideHover",
							);

							Missing_Sidecar.sidecar = String::new();

							assert_eq!(
								Unavailable
									.Invoke(Missing_Sidecar, Counting.clone())
									.await,

								Outcome::Gap(ProviderGap::MissingExtHost {
									kind:"Hover".to_string(),

									method:"$provideHover".to_string(),

									sidecar:String::new(),
								})
							);

							let Unknown_Method = Kind_Invocation(
								ProviderType::Enum::Hover,

								"$provideNotHover",
							);

							assert_eq!(
								Unavailable
									.Invoke(Unknown_Method, Counting.clone())
									.await,

								Outcome::Gap(ProviderGap::UnknownInvocation {
									kind:"Hover".to_string(),

									method:"$provideNotHover".to_string(),
								})
							);

							let Unsupported_Kind = Kind_Invocation(
								ProviderType::Enum::InlineEdit,

								"$provideInlineEdit",
							);

							let Unsupported_Outcome = Unavailable
								.Invoke(Unsupported_Kind, Counting.clone())
								.await;

							assert!(matches!(
								Unsupported_Outcome,

								Outcome::Gap(ProviderGap::Unsupported {
									ref kind,
									..
								}) if kind == "InlineEdit"
							));

							assert!(Unsupported_Outcome.Into_Result().is_err());

							assert_eq!(
								Calls.load(Ordering::SeqCst),

								0,

								"the invoker must never run for a rejected request"
							);

							assert!(
								Unavailable
									.MissingProvider(ProviderType::Enum::Hover)
									.is_err()
							);

							assert_eq!(
								Unavailable.ReportMissingProvider(
									ProviderType::Enum::Hover
								),

								Outcome::Gap(ProviderGap::MissingProvider {
									kind:"Hover".to_string(),
								})
							);

							Eventually(|| {
								let Metrics = Unavailable.Metrics();

								let Ledger = Unavailable.Ledger_Report();

								Metrics.gaps == 6
									&& Ledger.total == 6
									&& Ledger.gaps == 6
							})
							.await;

							let Metrics = Unavailable.Metrics();

							assert_eq!(Metrics.delivered, 0);

							assert_eq!(Metrics.failed, 0);

							assert_eq!(Metrics.fallbacks, 0);

							assert_eq!(Metrics.overloaded, 0);

							assert_eq!(Metrics.operations.submitted, 0);

							let Ledger = Unavailable.Ledger_Report();

							assert_eq!(Ledger.total, 6);

							assert_eq!(Ledger.gaps, 6);

							assert_eq!(Ledger.delivered, 0);

							assert_eq!(Ledger.failed, 0);

							// `Into_Result` never turns a failure or gap into
							// an empty success.
							assert!(Outcome::TimedOut.Into_Result().is_err());

							assert!(Outcome::Cancelled.Into_Result().is_err());

							assert!(
								Outcome::Failed(ProviderError::Forward {
									description:"downstream".to_string(),
								})
								.Into_Result()
								.is_err()
							);

							assert!(
								Outcome::Degraded(ProviderError::Transient {
									description:"transient".to_string(),
								})
								.Into_Result()
								.is_err()
							);

							assert!(
								Outcome::Gap(ProviderGap::Closed)
									.Into_Result()
									.is_err()
							);

							assert_eq!(
								Outcome::Delivered(json!(null)).as_str(),

								"Delivered"
							);

							assert_eq!(Outcome::TimedOut.as_str(), "TimedOut");

							assert_eq!(
								Outcome::Cancelled.as_str(),

								"Cancelled"
							);
						});
					},
				),

				Verify(
					"kind-overload-rejects-and-recovers",

					Kind_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Runtime = Runtime::New(
								Config::default()
									.With_Max_In_Flight(1)
									.With_Timeout(Duration::from_secs(5)),
							);

							let Gate = Arc::new(Semaphore::new(0));

							let Started = Arc::new(Semaphore::new(0));

							let Calls = Arc::new(AtomicUsize::new(0));

							let Invoker:Invoker = {
								let Gate = Gate.clone();

								let Started = Started.clone();

								let Calls = Calls.clone();

								Arc::new(
									move |_invocation:Invocation| -> InvokerFuture {
										let Gate = Gate.clone();

										let Started = Started.clone();

										let Calls = Calls.clone();

										Box::pin(async move {
											Calls.fetch_add(1, Ordering::SeqCst);

											Started.add_permits(1);

											Gate.acquire()
												.await
												.expect("gate permit")
												.forget();

											Ok(json!({ "ok":true }))
										})
									},
								)
							};

							let Request = Kind_Invocation(
								ProviderType::Enum::Hover,

								"$provideHover",
							);

							let First = Runtime
								.Submit(Request.clone(), Invoker.clone())
								.expect("first admitted");

							let First_Key = First.Key();

							Started
								.acquire()
								.await
								.expect("first started")
								.forget();

							let Rejected =
								Runtime.Invoke(Request, Invoker).await;

							assert_eq!(
								Rejected,

								Outcome::Gap(ProviderGap::Overloaded {
									max_in_flight:1,
								})
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 1);

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.overloaded, 1);

							assert_eq!(Metrics.gaps, 1);

							assert_eq!(Metrics.operations.rejected, 1);

							assert_eq!(Metrics.fallbacks, 0);

							assert_eq!(Runtime.In_Flight(), 1);

							assert_eq!(Runtime.Max_In_Flight(), 1);

							Gate.add_permits(1);

							assert_eq!(
								First.Wait().await,

								Outcome::Delivered(json!({ "ok":true }))
							);

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								let Ledger = Runtime.Ledger_Report();

								Metrics.delivered == 1
									&& Metrics.operations.completed == 1
									&& Metrics.operations.active == 0
									&& Ledger.total == 2
									&& Ledger.delivered == 1
							})
							.await;

							assert!(!Runtime.Cancel(First_Key).await);

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.delivered, 1);

							assert_eq!(Metrics.fallbacks, 0);

							assert_eq!(Metrics.operations.completed, 1);

							assert_eq!(Runtime.In_Flight(), 0);

							let Report = Runtime.Ledger_Report();

							assert_eq!(Report.total, 2);

							assert_eq!(Report.delivered, 1);

							assert_eq!(Report.gaps, 1);
						});
					},
				),

				Verify(
					"kind-timeout-cancels-provider-future",

					Kind_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Runtime = Runtime::New(
								Config::default()
									.With_Timeout(Duration::from_millis(80)),
							);

							let mut Completions = Runtime.Completions();

							let Dropped = Arc::new(AtomicBool::new(false));

							let Invoker:Invoker = {
								let Dropped = Dropped.clone();

								Arc::new(
									move |_invocation:Invocation| -> InvokerFuture {
										let Dropped = Dropped.clone();

										Box::pin(async move {
											let _Guard = DropFlag(Dropped);

											std::future::pending::<
												Result<Value, ProviderError>,
											>()
											.await
										})
									},
								)
							};

							let Began = std::time::Instant::now();

							let Settled = Runtime
								.Invoke(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Invoker,
								)
								.await;

							assert_eq!(Settled, Outcome::TimedOut);

							assert!(Began.elapsed() < Duration::from_secs(2));

							Eventually(|| Dropped.load(Ordering::SeqCst)).await;

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								let Ledger = Runtime.Ledger_Report();

								Metrics.timed_out == 1
									&& Metrics.operations.timed_out == 1
									&& Ledger.total == 1
									&& Ledger.failed == 1
							})
							.await;

							let Event = Next_Event(&mut Completions).await;

							assert_eq!(Event.outcome, Outcome::TimedOut);

							assert_eq!(
								Event.kind,

								Some(ProviderType::Enum::Hover)
							);

							assert_eq!(Event.protocol, None);

							assert_eq!(Event.method, "$provideHover");

							assert!(Event.key.is_some());

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.timed_out, 1);

							assert_eq!(Metrics.operations.timed_out, 1);

							assert_eq!(Metrics.delivered, 0);

							let Report = Runtime.Ledger_Report();

							assert_eq!(Report.total, 1);

							assert_eq!(Report.failed, 1);

							assert_eq!(Report.delivered, 0);

							assert_eq!(Report.gaps, 0);
						});
					},
				),

				Verify(
					"kind-cancel-by-key-and-drop",

					Kind_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Runtime = Runtime::New(
								Config::default()
									.With_Timeout(Duration::from_secs(5)),
							);

							let mut Completions = Runtime.Completions();

							let Dropped = Arc::new(AtomicBool::new(false));

							let Started = Arc::new(Semaphore::new(0));

							let Invoker = Pending_Invoker(
								Dropped.clone(),

								Started.clone(),
							);

							let Pending = Runtime
								.Submit(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Invoker,
								)
								.expect("admitted");

							let Key = Pending.Key();

							Started.acquire().await.expect("started").forget();

							assert!(Runtime.Cancel(Key).await);

							assert_eq!(
								Pending.Wait().await,

								Outcome::Cancelled
							);

							Eventually(|| Dropped.load(Ordering::SeqCst)).await;

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								let Ledger = Runtime.Ledger_Report();

								Metrics.cancelled == 1
									&& Metrics.operations.cancelled == 1
									&& Ledger.total == 1
									&& Ledger.failed == 1
							})
							.await;

							let Event = Next_Event(&mut Completions).await;

							assert_eq!(Event.outcome, Outcome::Cancelled);

							assert_eq!(
								Event.kind,

								Some(ProviderType::Enum::Hover)
							);

							assert_eq!(Event.protocol, None);

							assert_eq!(Event.method, "$provideHover");

							assert_eq!(Event.key, Some(Key));

							// Cancelling an already settled key is a no-op.
							assert!(!Runtime.Cancel(Key).await);

							// Dropping an armed `Pending` cancels
							// cooperatively.
							let Dropped_Future =
								Arc::new(AtomicBool::new(false));

							let Started_Again = Arc::new(Semaphore::new(0));

							let Invoker2 = Pending_Invoker(
								Dropped_Future.clone(),

								Started_Again.clone(),
							);

							let Second = Runtime
								.Submit(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Invoker2,
								)
								.expect("second admitted");

							Started_Again
								.acquire()
								.await
								.expect("second started")
								.forget();

							drop(Second);

							Eventually(|| {
								Dropped_Future.load(Ordering::SeqCst)
							})
							.await;

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								Metrics.cancelled == 2
									&& Metrics.operations.cancelled == 2
							})
							.await;

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.cancelled, 2);

							assert_eq!(Metrics.operations.cancelled, 2);

							assert_eq!(Metrics.delivered, 0);

							let Report = Runtime.Ledger_Report();

							assert_eq!(Report.total, 2);

							assert_eq!(Report.failed, 2);

							assert_eq!(Report.delivered, 0);

							assert_eq!(Report.gaps, 0);
						});
					},
				),

				Verify(
					"kind-retry-degrade-and-failure",

					Kind_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Runtime =
								Runtime::New(Config::default().With_Attempts(
									2,

									Duration::from_millis(1),

									true,
								));

							let Attempts = Arc::new(AtomicUsize::new(0));

							let Transient:Invoker = {
								let Attempts = Attempts.clone();

								Arc::new(
									move |_invocation:Invocation| -> InvokerFuture {
										let Attempts = Attempts.clone();

										Box::pin(async move {
											Attempts.fetch_add(1, Ordering::SeqCst);

											Err(ProviderError::Transient {
												description:"try again".to_string(),
											})
										})
									},
								)
							};

							let Settled = Runtime
								.Invoke(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Transient,
								)
								.await;

							assert_eq!(
								Settled,

								Outcome::Degraded(ProviderError::Transient {
									description:"try again".to_string(),
								})
							);

							assert_eq!(Attempts.load(Ordering::SeqCst), 2);

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								let Ledger = Runtime.Ledger_Report();

								Metrics.degraded == 1
									&& Metrics.operations.degraded == 1
									&& Metrics.operations.retries == 1
									&& Ledger.total == 1
									&& Ledger.degraded == 1
							})
							.await;

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.degraded, 1);

							assert_eq!(Metrics.failed, 0);

							assert_eq!(Metrics.operations.submitted, 1);

							assert_eq!(Metrics.operations.retries, 1);

							let Report = Runtime.Ledger_Report();

							assert_eq!(Report.degraded, 1);

							assert_eq!(Report.total, 1);

							assert_eq!(Report.delivered, 0);

							assert_eq!(Report.gaps, 0);

							// Strict mode (not best-effort) settles `Failed`
							// after the same retry bound.
							let Strict =
								Runtime::New(Config::default().With_Attempts(
									2,

									Duration::ZERO,

									false,
								));

							let Failing:Invoker = Arc::new(
								|_invocation:Invocation| -> InvokerFuture {
									Box::pin(async move {
										Err(ProviderError::Transient {
											description:"still failing"
												.to_string(),
										})
									})
								},
							);

							let Settled = Strict
								.Invoke(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Failing,
								)
								.await;

							assert_eq!(
								Settled,

								Outcome::Failed(ProviderError::Transient {
									description:"still failing".to_string(),
								})
							);

							Eventually(|| Strict.Metrics().failed == 1).await;

							assert_eq!(Strict.Metrics().operations.retries, 1);

							assert_eq!(Strict.Metrics().degraded, 0);

							// A non-retryable forward failure is attempted once
							// even under a multi-attempt policy.
							let Forward_Runtime =
								Runtime::New(Config::default().With_Attempts(
									3,

									Duration::ZERO,

									false,
								));

							let Forward_Attempts =
								Arc::new(AtomicUsize::new(0));

							let Forward:Invoker = {
								let Forward_Attempts = Forward_Attempts.clone();

								Arc::new(
									move |_invocation:Invocation| -> InvokerFuture {
										let Forward_Attempts = Forward_Attempts.clone();

										Box::pin(async move {
											Forward_Attempts
												.fetch_add(1, Ordering::SeqCst);

											Err(ProviderError::Forward {
												description:"ext host unreachable"
													.to_string(),
											})
										})
									},
								)
							};

							let Settled = Forward_Runtime
								.Invoke(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Forward,
								)
								.await;

							assert_eq!(
								Settled,

								Outcome::Failed(ProviderError::Forward {
									description:"ext host unreachable"
										.to_string(),
								})
							);

							assert_eq!(
								Forward_Attempts.load(Ordering::SeqCst),

								1
							);

							Eventually(|| {
								Forward_Runtime.Metrics().failed == 1
							})
							.await;

							assert_eq!(
								Forward_Runtime.Metrics().operations.retries,

								0
							);
						});
					},
				),

				Verify(
					"kind-fallback-policy-and-delegation",

					Kind_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Calls = Arc::new(AtomicUsize::new(0));

							let Counting:Invoker = {
								let Calls = Calls.clone();

								Arc::new(
									move |_invocation:Invocation| -> InvokerFuture {
										let Calls = Calls.clone();

										Box::pin(async move {
											Calls.fetch_add(1, Ordering::SeqCst);

											Ok(json!("delegated"))
										})
									},
								)
							};

							let Missing = || {
								let mut Request = Kind_Invocation(
									ProviderType::Enum::Hover,

									"$provideHover",
								);

								Request.sidecar = String::new();

								Request
							};

							let Unavailable = Runtime::New(
								Config::default()
									.With_Fallback(Fallback::Unavailable),
							);

							let Settled = Unavailable
								.Invoke(Missing(), Counting.clone())
								.await;

							assert_eq!(
								Settled,

								Outcome::Gap(ProviderGap::MissingExtHost {
									kind:"Hover".to_string(),

									method:"$provideHover".to_string(),

									sidecar:String::new(),
								})
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 0);

							assert_eq!(Unavailable.Metrics().gaps, 1);

							assert_eq!(Unavailable.Metrics().fallbacks, 0);

							assert!(Settled.Into_Result().is_err());

							let Legacy = Runtime::New(
								Config::default()
									.With_Fallback(Fallback::Legacy),
							);

							let Settled = Legacy
								.Invoke(Missing(), Counting.clone())
								.await;

							assert_eq!(
								Settled,

								Outcome::Delivered(json!("delegated"))
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 1);

							assert_eq!(Legacy.Metrics().fallbacks, 1);

							assert_eq!(Legacy.Metrics().gaps, 1);

							assert!(
								Legacy
									.MissingProvider(ProviderType::Enum::Hover)
									.is_ok()
							);

							assert_eq!(Legacy.Metrics().gaps, 2);

							assert_eq!(Legacy.Metrics().fallbacks, 1);

							assert_eq!(
								Legacy.ReportMissingProvider(
									ProviderType::Enum::Hover
								),

								Outcome::Gap(ProviderGap::MissingProvider {
									kind:"Hover".to_string(),
								})
							);

							assert_eq!(Legacy.Metrics().gaps, 3);

							// Degraded fallback policy delegates too.
							let Degraded = Runtime::New(
								Config::default()
									.With_Fallback(Fallback::Degraded),
							);

							let Settled = Degraded
								.Invoke(Missing(), Counting.clone())
								.await;

							assert_eq!(
								Settled,

								Outcome::Delivered(json!("delegated"))
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 2);

							assert_eq!(Degraded.Metrics().fallbacks, 1);

							assert_eq!(Degraded.Metrics().gaps, 1);

							// A failing delegated invocation surfaces `Failed`,
							// never an empty `Ok`.
							let Failing:Invoker = Arc::new(
								|_invocation:Invocation| -> InvokerFuture {
									Box::pin(async move {
										Err(ProviderError::Forward {
											description:"legacy failed"
												.to_string(),
										})
									})
								},
							);

							let Settled =
								Legacy.Invoke(Missing(), Failing).await;

							assert_eq!(
								Settled,

								Outcome::Failed(ProviderError::Forward {
									description:"legacy failed".to_string(),
								})
							);

							assert!(Settled.Into_Result().is_err());

							assert_eq!(Legacy.Metrics().fallbacks, 2);

							assert_eq!(Legacy.Metrics().gaps, 4);
						});
					},
				),

				Verify(
					"protocol-admission-delivery-and-gaps",

					Protocol_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Seen = Arc::new(Mutex::new(
								None::<ProtocolInvocation>,
							));

							let Calls = Arc::new(AtomicUsize::new(0));

							let Invoker:ProtocolInvoker = {
								let Seen = Seen.clone();

								let Calls = Calls.clone();

								Arc::new(
									move |Invocation:ProtocolInvocation| -> InvokerFuture {
										let Seen = Seen.clone();

										let Calls = Calls.clone();

										Box::pin(async move {
											Calls.fetch_add(1, Ordering::SeqCst);

											*Seen.lock().unwrap_or_else(Hosted::Poison::Recover::Fn) =
												Some(Invocation);

											Ok(json!({ "accounts":[] }))
										})
									},
								)
							};

							let Runtime = Runtime::New(Config::default());

							let mut Request = Protocol_Invocation(
								"ExtHostAuthentication",

								"$getAccounts",
							);

							Request.request_id = Some("req-auth-1".to_string());

							Request.arguments = json!(["github"]);

							let Settled = Runtime
								.Invoke_Protocol(
									Request.clone(),

									Invoker.clone(),
								)
								.await;

							assert_eq!(
								Settled,

								Outcome::Delivered(json!({ "accounts":[] }))
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 1);

							let Recorded = Seen
								.lock()
								.unwrap_or_else(Hosted::Poison::Recover::Fn)
								.clone()
								.expect("protocol invocation recorded");

							assert_eq!(Recorded, Request);

							assert_eq!(
								Recorded.protocol,

								"ExtHostAuthentication"
							);

							assert_eq!(Recorded.method, "$getAccounts");

							assert_eq!(Recorded.sidecar, "cocoon-main");

							assert_eq!(Recorded.arguments, json!(["github"]));

							assert_eq!(
								Recorded.request_id.as_deref(),

								Some("req-auth-1")
							);

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								let Ledger = Runtime.Ledger_Report();

								Metrics.delivered == 1
									&& Metrics.operations.completed == 1
									&& Ledger.total == 1
									&& Ledger.delivered == 1
							})
							.await;

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.delivered, 1);

							assert_eq!(Metrics.gaps, 0);

							assert_eq!(Metrics.fallbacks, 0);

							assert_eq!(Metrics.operations.submitted, 1);

							assert_eq!(Metrics.operations.completed, 1);

							let Ledger = Runtime.Ledger_Report();

							assert_eq!(Ledger.total, 1);

							assert_eq!(Ledger.delivered, 1);

							assert_eq!(Ledger.gaps, 0);

							assert!(Ledger.surfaces.iter().any(
								|(Name, Stats)| {
									Name == "$getAccounts"
										&& Stats.delivered == 1
								}
							));

							// Protocol pre-admission gaps are structured and
							// never run the invoker under `Unavailable`.
							let Unavailable = Runtime::New(
								Config::default()
									.With_Fallback(Fallback::Unavailable),
							);

							let Unknown_Method = Protocol_Invocation(
								"ExtHostAuthentication",

								"$notAProtocolMethod",
							);

							assert_eq!(
								Unavailable
									.Invoke_Protocol(
										Unknown_Method,

										Invoker.clone()
									)
									.await,

								Outcome::Gap(ProviderGap::UnknownInvocation {
									kind:"ExtHostAuthentication".to_string(),

									method:"$notAProtocolMethod".to_string(),
								})
							);

							let Unknown_Protocol = Protocol_Invocation(
								"ExtHostNotAProtocol",

								"$getSession",
							);

							assert_eq!(
								Unavailable
									.Invoke_Protocol(
										Unknown_Protocol,

										Invoker.clone()
									)
									.await,

								Outcome::Gap(ProviderGap::Unsupported {
									kind:"ExtHostNotAProtocol".to_string(),

									reason:"protocol is not in the derived \
										protocol catalog"
										.to_string(),
								})
							);

							let mut Missing_Sidecar = Protocol_Invocation(
								"ExtHostAuthentication",

								"$getAccounts",
							);

							Missing_Sidecar.sidecar = String::new();

							assert_eq!(
								Unavailable
									.Invoke_Protocol(
										Missing_Sidecar,

										Invoker.clone()
									)
									.await,

								Outcome::Gap(ProviderGap::MissingExtHost {
									kind:"ExtHostAuthentication".to_string(),

									method:"$getAccounts".to_string(),

									sidecar:String::new(),
								})
							);

							let Empty_Method = Protocol_Invocation(
								"ExtHostAuthentication",

								"",
							);

							assert_eq!(
								Unavailable
									.Invoke_Protocol(
										Empty_Method,

										Invoker.clone()
									)
									.await,

								Outcome::Gap(ProviderGap::InvalidRequest {
									reason:"empty invocation method"
										.to_string(),
								})
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 1);

							Eventually(|| {
								let Metrics = Unavailable.Metrics();

								let Ledger = Unavailable.Ledger_Report();

								Metrics.gaps == 4
									&& Ledger.total == 4
									&& Ledger.gaps == 4
							})
							.await;

							assert_eq!(Unavailable.Metrics().fallbacks, 0);

							assert_eq!(Unavailable.Metrics().delivered, 0);

							// Under `Legacy`, an unsupported protocol method is
							// delegated to the caller's existing path.
							let Legacy = Runtime::New(
								Config::default()
									.With_Fallback(Fallback::Legacy),
							);

							let Delegated = Protocol_Invocation(
								"ExtHostNotAProtocol",

								"$getSession",
							);

							let Settled = Legacy
								.Invoke_Protocol(Delegated, Invoker.clone())
								.await;

							assert_eq!(
								Settled,

								Outcome::Delivered(json!({ "accounts":[] }))
							);

							assert_eq!(Calls.load(Ordering::SeqCst), 2);

							assert_eq!(Legacy.Metrics().fallbacks, 1);

							assert_eq!(Legacy.Metrics().gaps, 1);
						});
					},
				),

				Verify(
					"protocol-cancel-timeout-and-completion-routing",

					Protocol_Surface,

					Family,

					|| {
						Shared_Run(async {
							let Runtime = Runtime::New(
								Config::default()
									.With_Timeout(Duration::from_secs(5)),
							);

							let mut Completions = Runtime.Completions();

							let Dropped = Arc::new(AtomicBool::new(false));

							let Started = Arc::new(Semaphore::new(0));

							let Invoker:ProtocolInvoker = {
								let Dropped = Dropped.clone();

								let Started = Started.clone();

								Arc::new(
									move |_invocation:ProtocolInvocation| -> InvokerFuture {
										let Dropped = Dropped.clone();

										let Started = Started.clone();

										Box::pin(async move {
											let _Guard = DropFlag(Dropped);

											Started.add_permits(1);

											std::future::pending::<
												Result<Value, ProviderError>,
											>()
											.await
										})
									},
								)
							};

							let Pending = Runtime
								.Submit_Protocol(
									Protocol_Invocation(
										"ExtHostAuthentication",

										"$getSession",
									),

									Invoker,
								)
								.expect("protocol admitted");

							let Key = Pending.Key();

							Started
								.acquire()
								.await
								.expect("invoker started")
								.forget();

							assert!(Runtime.Cancel(Key).await);

							assert_eq!(
								Pending.Wait().await,

								Outcome::Cancelled
							);

							Eventually(|| Dropped.load(Ordering::SeqCst)).await;

							Eventually(|| {
								let Metrics = Runtime.Metrics();

								let Ledger = Runtime.Ledger_Report();

								Metrics.cancelled == 1
									&& Metrics.operations.cancelled == 1
									&& Ledger.total == 1
									&& Ledger.failed == 1
							})
							.await;

							let Event = Next_Event(&mut Completions).await;

							assert_eq!(Event.outcome, Outcome::Cancelled);

							assert_eq!(Event.kind, None);

							assert_eq!(
								Event.protocol.as_deref(),

								Some("ExtHostAuthentication")
							);

							assert_eq!(Event.method, "$getSession");

							assert_eq!(Event.key, Some(Key));

							let Metrics = Runtime.Metrics();

							assert_eq!(Metrics.cancelled, 1);

							assert_eq!(Metrics.operations.cancelled, 1);

							assert_eq!(Metrics.delivered, 0);

							assert_eq!(Metrics.gaps, 0);

							let Report = Runtime.Ledger_Report();

							assert_eq!(Report.total, 1);

							assert_eq!(Report.failed, 1);

							assert_eq!(Report.gaps, 0);

							// Protocol timeout settles `TimedOut` and routes a
							// completion carrying the protocol key.
							let Timed_Runtime = Runtime::New(
								Config::default()
									.With_Timeout(Duration::from_millis(80)),
							);

							let mut Timed_Completions =
								Timed_Runtime.Completions();

							let Timed_Dropped =
								Arc::new(AtomicBool::new(false));

							let Timed_Invoker:ProtocolInvoker = {
								let Timed_Dropped = Timed_Dropped.clone();

								Arc::new(
									move |_invocation:ProtocolInvocation| -> InvokerFuture {
										let Timed_Dropped = Timed_Dropped.clone();

										Box::pin(async move {
											let _Guard = DropFlag(Timed_Dropped);

											std::future::pending::<
												Result<Value, ProviderError>,
											>()
											.await
										})
									},
								)
							};

							let Settled = Timed_Runtime
								.Invoke_Protocol(
									Protocol_Invocation(
										"ExtHostComments",

										"$provideCommentingRanges",
									),

									Timed_Invoker,
								)
								.await;

							assert_eq!(Settled, Outcome::TimedOut);

							Eventually(|| Timed_Dropped.load(Ordering::SeqCst))
								.await;

							Eventually(|| {
								let Metrics = Timed_Runtime.Metrics();

								let Ledger = Timed_Runtime.Ledger_Report();

								Metrics.timed_out == 1
									&& Metrics.operations.timed_out == 1
									&& Ledger.total == 1
									&& Ledger.failed == 1
							})
							.await;

							let Event =
								Next_Event(&mut Timed_Completions).await;

							assert_eq!(Event.outcome, Outcome::TimedOut);

							assert_eq!(Event.kind, None);

							assert_eq!(
								Event.protocol.as_deref(),

								Some("ExtHostComments")
							);

							assert_eq!(
								Event.method,

								"$provideCommentingRanges"
							);

							assert!(Event.key.is_some());

							assert_eq!(
								Timed_Runtime.Metrics().operations.timed_out,

								1
							);
						});
					},
				),

				Verify(
					"shared-runtime-delivers-monotonically",

					Shared_Surface,

					Family,

					|| {
						let First = Runtime::Shared();

						let Second = Runtime::Shared();

						assert!(std::ptr::eq(First, Second));

						Shared_Run(async {
							let Before = First.Metrics().delivered;

							let Settled = First
								.Invoke(
									Kind_Invocation(
										ProviderType::Enum::Hover,

										"$provideHover",
									),

									Immediate_Invoker(json!({ "shared":true })),
								)
								.await;

							assert_eq!(
								Settled,

								Outcome::Delivered(json!({ "shared":true }))
							);

							Eventually(|| {
								First.Metrics().delivered >= Before + 1
							})
							.await;

							assert!(First.Metrics().delivered >= 1);

							assert_eq!(First.Max_In_Flight(), 16);
						});
					},
				),
			],
		)
	}
}
