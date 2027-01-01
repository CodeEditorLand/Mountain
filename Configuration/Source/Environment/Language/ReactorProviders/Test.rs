//! # LibraryMountain::Environment::Language::ReactorProviders::Test: provider catalog and proactor tests
//!
//! ## Contract
//!
//! - Catalog tests pin the live fact-derived counts, mapped descriptors, plan
//!   coverage and structural gaps without any live extension host.
//! - Proactor tests cover bounded in-flight admission and overload, timeout,
//!   cooperative cancellation, completion routing order, missing
//!   provider/ext-host structured fallback versus legacy delegation, retry
//!   degradation and metrics.
//! - Every test runs on the one shared Tokio runtime
//!   (`Proactor::Shared::Get()`), never a per-test runtime; each proactor
//!   runtime is created inside that shared runtime.
//!
//! ## Limits
//!
//! - Tests use fake invokers only; no sidecar, Vine connection or Tauri
//!   application is started.
//! - The process-wide `Runtime::Shared()` test is monotonic on its cumulative
//!   counters.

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
	Routing::{Policy, Route as RoutingRoute},
};

use serde_json::{Value, json};

use tokio::sync::{Semaphore, broadcast};

use super::{
	Proactor::{
		Config::Configuration,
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
		Shared,
	},
	Providers::{
		Catalog::Catalog,
		Gap::Gap,
		RegistrationWire::RegistrationWire,
	},
};

/// Build one invocation for a derived provider method.
fn Kind_Invocation(kind:ProviderType::DTOProviderType, method:&str) -> Invocation {

	Invocation {
		kind,

		method:method.to_string(),

		sidecar:"cocoon-main".to_string(),

		handle:7,

		arguments:vec![json!(7), json!("file:///workspace/main.rs")],

		request_id:None,
	}
}

/// Invoker returning `value` immediately.
fn Immediate_Invoker(value:Value) -> Invoker {

	Arc::new(move |_invocation:Invocation| -> InvokerFuture {
		let value = value.clone();

		Box::pin(async move { Ok(value) })
	})
}

/// Poll `condition` with short sleeps for a bounded number of iterations.
async fn Eventually(mut condition:impl FnMut() -> bool) {

	for _ in 0..2000 {
		if condition() {
			return;
		}

		tokio::time::sleep(Duration::from_millis(1)).await;
	}

	panic!("condition did not hold within the bounded wait");
}

/// Await the next broadcast completion event within a generous deadline.
async fn Next_Event(
	receiver:&mut broadcast::Receiver<CompletionEvent>,
) -> CompletionEvent {

	tokio::time::timeout(Duration::from_secs(5), receiver.recv())
		.await
		.expect("completion event within deadline")
		.expect("completion channel still open")
}

/// Sets a flag when the provider future is dropped.
struct DropFlag(Arc<AtomicBool>);

impl Drop for DropFlag {

	fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
}

/// Provider descriptors, API rows, plan coverage and gaps derive from facts.
#[test]
fn catalog_derives_provider_descriptors_and_gaps() {

	let catalog = Catalog::Current();

	assert!(std::ptr::eq(catalog, Catalog::Current()));

	let summary = catalog.summary();

	assert!(std::ptr::eq(summary, catalog.summary()));

	// The catalog summary is a relational projection of the live facts: counts
	// agree with each other and no table is empty or pinned to a literal.
	assert!(summary.provider_kinds > 0);

	assert!(summary.registration_wires > 0);

	assert!(summary.protocols > 0);

	assert!(summary.protocols_with_provider_callback <= summary.protocols);

	assert!(summary.registration_apis > 0);

	assert_eq!(
		summary.apis_mapped + summary.apis_unmapped,

		summary.registration_apis
	);

	assert_eq!(summary.apis_unmapped, 0);

	assert!(summary.apis_with_generated_surface <= summary.registration_apis);

	assert!(summary.kinds_with_invocation <= summary.provider_kinds);

	assert!(summary.kinds_with_feature_surface <= summary.provider_kinds);

	assert!(summary.kinds_in_schema <= summary.provider_kinds);

	assert!(summary.generated_invocations > 0);

	assert!(summary.generated_registrations > 0);

	assert_eq!(
		summary
			.gaps
			.iter()
			.filter(|gap| matches!(gap, Gap::APIWithoutProviderKind { .. }))
			.count(),

		0
	);

	assert_eq!(summary.gap_count(), summary.gaps.len());

	assert!(summary.gap_count() > 0);

	assert!(!summary.has_gap(&Gap::APIWithoutProviderKind {
		api:"lm.registerMcpServerDefinitionProvider".to_string(),
	}));

	assert!(summary.has_gap(&Gap::ProviderKindWithoutInvocation {
		kind:"InlineEdit".to_string(),
	}));

	assert!(summary.has_gap(&Gap::ProviderKindWithoutInvocation {
		kind:"MappedEdits".to_string(),
	}));

	assert!(!summary.has_gap(&Gap::ProviderKindWithoutFeatureSurface {
		kind:"WorkspaceSymbol".to_string(),
	}));

	assert!(summary.has_gap(&Gap::FeatureSurfaceNotInSchema {
		kind:"NewSymbolNames".to_string(),

		surface:
			"VSCodeAPI/languages/registerNewSymbolNamesProvider".to_string(),
	}));

	let hover = catalog
		.descriptor(ProviderType::DTOProviderType::Hover)
		.expect("hover descriptor");

	assert_eq!(hover.primary_invocation, Some("$provideHover"));

	assert_eq!(
		hover.feature_surface,

		Some("VSCodeAPI/languages/registerHoverProvider")
	);

	assert_eq!(
		hover.api_key.as_deref(),

		Some("languages.registerHoverProvider")
	);

	assert!(hover.schema_present);

	assert!(hover.gaps.is_empty());

	assert!(hover.registration_wires.iter().any(|wire| {
		wire.wire == "registerHoverProvider"
			&& wire.table == "MainThreadLanguageFeaturesShape"
			&& wire.generated_surface.as_deref()

				== Some(
					"ExtHostRPC/MainThreadLanguageFeaturesShape/\
					 $registerHoverProvider",
				)
	}));

	assert!(hover.registration_wires.iter().any(|wire| {
		wire.wire == "register_hover_provider"
			&& wire.table == "LegacyNotification"
			&& wire.generated_surface.is_none()
	}));

	assert_eq!(
		hover.generated_invocations,

		vec![
			"ExtHostRPC/ExtHostLanguageFeaturesShape/$provideHover".to_string()
		]
	);

	let completion = catalog
		.descriptor(ProviderType::DTOProviderType::Completion)
		.expect("completion descriptor");

	assert_eq!(completion.primary_invocation, Some("$provideCompletionItems"));

	assert_eq!(
		completion.api_key.as_deref(),

		Some("languages.registerCompletionItemProvider")
	);

	assert_eq!(
		catalog
			.descriptor(ProviderType::DTOProviderType::SemanticTokens)
			.expect("semantic tokens descriptor")
			.primary_invocation,

		Some("$provideDocumentSemanticTokens")
	);

	assert_eq!(
		catalog
			.descriptor(ProviderType::DTOProviderType::DocumentRangeSemanticTokens)
			.expect("range semantic tokens descriptor")
			.primary_invocation,

		Some("$provideDocumentRangeSemanticTokens")
	);

	let call = catalog
		.descriptor(ProviderType::DTOProviderType::CallHierarchy)
		.expect("call hierarchy descriptor");

	assert!(call.primary_invocation.is_some());

	assert!(call.invocation_methods.contains(&"$prepareCallHierarchy"));

	assert!(
		call.invocation_methods.contains(&"$provideCallHierarchyIncomingCalls")
	);

	assert_eq!(
		call.feature_surface,

		Some("VSCodeAPI/languages/registerCallHierarchyProvider")
	);

	assert!(!call.gaps.contains(&Gap::ProviderKindWithoutFeatureSurface {
		kind:"CallHierarchy".to_string(),
	}));

	let inline = catalog
		.descriptor(ProviderType::DTOProviderType::InlineEdit)
		.expect("inline edit descriptor");

	assert!(inline.primary_invocation.is_none());

	assert!(inline.gaps.contains(&Gap::ProviderKindWithoutInvocation {
		kind:"InlineEdit".to_string(),
	}));

	let hover_api =
		catalog.api("languages.registerHoverProvider").expect("hover API row");

	assert_eq!(hover_api.provider_kind, Some(ProviderType::DTOProviderType::Hover));

	assert_eq!(hover_api.invocation_method, Some("$provideHover"));

	assert_eq!(
		hover_api.feature_surface,

		Some("VSCodeAPI/languages/registerHoverProvider")
	);

	assert!(hover_api.gaps.is_empty());

	assert_eq!(hover_api.source, "vscode-api");

	let workspace_symbol = catalog
		.api("languages.registerWorkspaceSymbolProvider")
		.expect("workspace symbol API row");

	assert_eq!(
		workspace_symbol.provider_kind,

		Some(ProviderType::DTOProviderType::WorkspaceSymbol)
	);

	assert_eq!(
		workspace_symbol.feature_surface,

		Some("VSCodeAPI/languages/registerWorkspaceSymbolProvider")
	);

	assert_eq!(workspace_symbol.protocol, None);

	let mcp = catalog
		.api("lm.registerMcpServerDefinitionProvider")
		.expect("MCP API row");

	assert_eq!(mcp.provider_kind, None);

	assert_eq!(mcp.protocol.as_deref(), Some("ExtHostMcp"));

	assert!(mcp.gaps.is_empty());

	assert_eq!(summary.capability_coverage.total, summary.provider_kinds);

	assert_eq!(
		summary.capability_coverage.available + summary.capability_coverage.missing,

		summary.capability_coverage.total
	);

	assert_eq!(summary.capability_coverage.degraded.Value(), 0);

	assert_eq!(summary.capability_coverage.unavailable, 0);

	assert!(summary.capability_coverage.missing > 0);

	assert!(summary.capability_coverage.fallback > 0);

	assert_eq!(summary.compatible.total, summary.provider_kinds);

	assert_eq!(
		summary.compatible.unverified + summary.compatible.gaps,

		summary.compatible.total
	);

	assert!(summary.parity.gaps > 0);

	let compatible = catalog.resolve("$provideHover", &Policy::Compatible());

	assert!(!compatible.is_gap());

	assert_eq!(compatible.route, Some(RoutingRoute::Native));

	assert!(catalog.resolve("$provideHover", &Policy::Parity()).is_gap());
}

/// `FileDecoration` is a relay-derived provider kind: its invocation
/// `$provideFileDecoration` is declared on `ExtHostDecorations` by the
/// generated transport manifest rather than on the generated
/// `ExtHostLanguageFeaturesShape` table, its registration wire is derived
/// from the generated `window` API surface, and the registration API row maps
/// to the kind.
#[test]
fn catalog_derives_file_decoration_relay_kind() {

	let catalog = Catalog::Current();

	let decoration = catalog
		.descriptor(ProviderType::DTOProviderType::FileDecoration)
		.expect("file decoration descriptor");

	assert_eq!(decoration.label, "FileDecoration");

	assert_eq!(decoration.primary_invocation, Some("$provideFileDecoration"));

	assert_eq!(decoration.invocation_methods, vec!["$provideFileDecoration"]);

	assert!(decoration.generated_invocations.is_empty());

	assert_eq!(
		decoration.feature_surface,

		Some("VSCodeAPI/window/registerFileDecorationProvider")
	);

	assert_eq!(
		decoration.api_key.as_deref(),

		Some("window.registerFileDecorationProvider")
	);

	assert!(decoration.schema_present);

	assert!(decoration.gaps.is_empty());

	assert_eq!(
		decoration.registration_wires,

		vec![RegistrationWire {
			wire:"registerFileDecorationProvider",
			table:"GeneratedProviderSurface",
			generated_surface:None,
		}]
	);

	let api = catalog
		.api("window.registerFileDecorationProvider")
		.expect("file decoration API row");

	assert_eq!(api.provider_kind, Some(ProviderType::DTOProviderType::FileDecoration));

	assert_eq!(api.protocol, None);

	assert_eq!(api.invocation_method, Some("$provideFileDecoration"));

	assert_eq!(
		api.feature_surface,

		Some("VSCodeAPI/window/registerFileDecorationProvider")
	);

	assert!(api.gaps.is_empty());

	assert!(
		catalog
			.protocol("ExtHostDecorations")
			.expect("ExtHostDecorations protocol descriptor")
			.has_method("$provideFileDecoration")
	);

	assert_eq!(
		catalog.resolve("$provideFileDecoration", &Policy::Compatible()).route,

		Some(RoutingRoute::Native)
	);
}

/// A registration API whose snake-case wire ends in lowercase `_provider`
/// maps to its kind after case-insensitive suffix normalization, and kinds
/// omitted by `ILanguageFeaturesService` fall back to exact surface
/// rows.
#[test]
fn catalog_maps_range_formatting_and_generated_feature_fallback() {

	let catalog = Catalog::Current();

	let range = catalog
		.api("languages.registerDocumentRangeFormattingEditProvider")
		.expect("range formatting API row");

	assert_eq!(
		range.provider_kind,

		Some(ProviderType::DTOProviderType::DocumentRangeFormatting)
	);

	assert_eq!(range.protocol, None);

	assert_eq!(
		range.invocation_method,

		Some("$provideDocumentRangeFormattingEdits")
	);

	assert_eq!(
		range.feature_surface,

		Some("VSCodeAPI/languages/registerDocumentRangeFormattingEditProvider")
	);

	assert_eq!(
		range.generated_surface,

		Some("VSCodeAPI/languages/registerDocumentRangeFormattingEditProvider")
	);

	assert!(range.gaps.is_empty());

	let type_hierarchy = catalog
		.descriptor(ProviderType::DTOProviderType::TypeHierarchy)
		.expect("type hierarchy descriptor");

	assert_eq!(
		type_hierarchy.feature_surface,

		Some("VSCodeAPI/languages/registerTypeHierarchyProvider")
	);

	assert!(type_hierarchy.schema_present);

	assert!(type_hierarchy.gaps.is_empty());

	assert!(
		catalog
			.descriptor(ProviderType::DTOProviderType::InlineEdit)
			.expect("inline edit descriptor")
			.feature_surface
			.is_none()
	);

	let mapped = catalog
		.api("workspace.registerTextDocumentContentProvider")
		.expect("text document content API row");

	assert_eq!(
		mapped.generated_surface,

		Some("VSCodeAPI/workspace/registerTextDocumentContentProvider")
	);

	assert_eq!(
		mapped.protocol.as_deref(),

		Some("ExtHostDocumentContentProviders")
	);
}

/// Every generated camelCase `MainThreadLanguageFeaturesShape` registration
/// wire is attached to exactly one provider kind, including the wires whose
/// upstream names differ from their provider kind labels.
#[test]
fn catalog_derives_all_main_thread_registration_wires() {

	let catalog = Catalog::Current();

	let mut wires:Vec<&str> = Vec::new();

	for descriptor in catalog.descriptors() {
		for wire in &descriptor.registration_wires {
			if wire.table == "MainThreadLanguageFeaturesShape" {
				wires.push(wire.wire);
			}
		}
	}

	assert!(!wires.is_empty());

	let mut Sorted = wires.clone();

	Sorted.sort_unstable();

	Sorted.dedup();

	// Every generated camelCase registration wire is attached to exactly one
	// provider kind: no wire is duplicated across descriptors.
	assert_eq!(Sorted.len(), wires.len(), "duplicate main-thread registration wire");

	for (kind, wire) in [
		(ProviderType::DTOProviderType::CodeAction, "registerCodeActionSupport"),

		(ProviderType::DTOProviderType::Color, "registerDocumentColorProvider"),

		(ProviderType::DTOProviderType::Completion, "registerCompletionsProvider"),

		(
			ProviderType::DTOProviderType::DocumentDropEdit,

			"registerDocumentOnDropEditProvider",
		),

		(
			ProviderType::DTOProviderType::DocumentFormatting,

			"registerDocumentFormattingSupport",
		),

		(ProviderType::DTOProviderType::DocumentPasteEdit, "registerPasteEditProvider"),

		(
			ProviderType::DTOProviderType::DocumentRangeSemanticTokens,

			"registerDocumentRangeSemanticTokensProvider",
		),

		(
			ProviderType::DTOProviderType::InlineCompletion,

			"registerInlineCompletionsSupport",
		),

		(ProviderType::DTOProviderType::WorkspaceSymbol, "registerNavigateTypeSupport"),
	] {
		assert!(
			catalog
				.descriptor(kind)
				.expect("provider descriptor")
				.registration_wires
				.iter()
				.any(|entry| {
					entry.wire == wire
						&& entry.table == "MainThreadLanguageFeaturesShape"
				}),

			"{kind:?} must own {wire}"
		);
	}
}

/// Every registration API outside the provider kinds maps to a derived
/// protocol descriptor rather than staying unmapped. `FileDecoration` is a
/// relay-derived kind covered by
/// `catalog_derives_file_decoration_relay_kind`, so its API row is not listed
/// here.
#[test]
fn catalog_maps_non_provider_apis_to_protocols() {

	let catalog = Catalog::Current();

	for (key, protocol) in [
		(
			"authentication.registerAuthenticationProvider",

			"ExtHostAuthentication",
		),

		("debug.registerDebugConfigurationProvider", "ExtHostDebugService"),

		("lm.registerLanguageModelChatProvider", "ExtHostChatProvider"),

		("lm.registerMcpServerDefinitionProvider", "ExtHostMcp"),

		(
			"notebooks.registerNotebookCellStatusBarItemProvider",

			"ExtHostNotebook",
		),

		("tasks.registerTaskProvider", "ExtHostTask"),

		("window.registerCustomEditorProvider", "ExtHostCustomEditors"),

		("window.registerTerminalLinkProvider", "ExtHostTerminalService"),

		("window.registerTerminalProfileProvider", "ExtHostTerminalService"),

		("window.registerTreeDataProvider", "ExtHostTreeViews"),

		("window.registerWebviewViewProvider", "ExtHostWebviewViews"),

		("workspace.registerFileSystemProvider", "ExtHostFileSystem"),

		("workspace.registerTaskProvider", "ExtHostTask"),

		(
			"workspace.registerTextDocumentContentProvider",

			"ExtHostDocumentContentProviders",
		),

		("workspace.registerTimelineProvider", "ExtHostTimeline"),

		("workspace.registerWorkspaceTimelineProvider", "ExtHostTimeline"),
	] {
		let api = catalog.api(key).expect("registration API row");

		assert_eq!(api.provider_kind, None, "{key} must not invent a kind");

		assert_eq!(api.protocol.as_deref(), Some(protocol), "{key}");

		assert!(api.gaps.is_empty(), "{key} must have no API gap");

		assert!(
			catalog.protocol(protocol).is_some(),

			"{key} protocol {protocol} must be in the catalog"
		);
	}

	assert!(catalog.protocol("ExtHostLanguageFeatures").is_none());

	assert!(
		catalog.protocol("ExtHostAiSettingsSearch").is_some(),

		"AI settings-search protocol must be retained through the provider \
		 reverse-request allow-list"
	);

	assert_eq!(catalog.protocols().len(), catalog.summary().protocols);
}

/// Protocol descriptors carry the exact manifest/generated methods the hooks
/// validate against.
#[test]
fn catalog_derives_protocol_methods_from_manifest_and_generated_rpc() {

	let catalog = Catalog::Current();

	let authentication = catalog
		.protocol("ExtHostAuthentication")
		.expect("authentication protocol");

	assert_eq!(authentication.shape, "ExtHostAuthenticationShape");

	for method in [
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
		assert!(authentication.has_method(method), "missing {method}");
	}

	let get_session =
		authentication.method("$getSession").expect("getSession method");

	assert_eq!(get_session.wire, "ExtHostAuthentication$getSession");

	assert!(get_session.request);

	assert!(
		authentication
			.provider_callbacks
			.contains(&"$registerDynamicAuthProvider".to_string())
	);

	assert_eq!(
		catalog
			.protocol("ExtHostComments")
			.expect("comments protocol")
			.wire("$provideCommentingRanges"),

		Some("ExtHostComments$provideCommentingRanges")
	);

	let chat = catalog
		.protocol("ExtHostChatProvider")
		.expect("chat provider protocol");

	assert_eq!(chat.shape, "ExtHostLanguageModelsShape");

	assert!(chat.has_method("$provideLanguageModelChatInfo"));

	assert!(chat.has_method("$isFileIgnored"));

	assert!(
		catalog
			.protocol("ExtHostLanguageModelTools")
			.expect("language model tools protocol")
			.has_method("$invokeTool")
	);

	assert!(
		catalog
			.protocol("ExtHostEmbeddings")
			.expect("embeddings protocol")
			.has_method("$provideEmbeddings")
	);

	assert!(
		catalog
			.protocol("ExtHostAiEmbeddingVector")
			.expect("AI embedding vector protocol")
			.has_method("$provideAiEmbeddingVector")
	);

	let settings = catalog
		.protocol("ExtHostAiSettingsSearch")
		.expect("AI settings-search protocol");

	assert_eq!(settings.shape, "ExtHostAiSettingsSearchShape");

	assert!(!settings.has_provider_callback());

	let start_search =
		settings.method("$startSearch").expect("$startSearch manifest request");

	assert_eq!(start_search.wire, "ExtHostAiSettingsSearch$startSearch");

	assert!(start_search.request);

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostAiSettingsSearch$startSearch"
	));

	assert!(!super::Protocols::Is_Protocol_Notification(
		"ExtHostAiSettingsSearch$startSearch"
	));
}

/// Protocol wire detection accepts only catalogued protocol/method pairs.
#[test]
fn protocol_wire_detection_matches_catalog() {

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostAuthentication$getSession"
	));

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostAuthentication$registerXaaAuthProvider"
	));

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostComments$provideCommentingRanges"
	));

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostChatProvider$provideLanguageModelChatInfo"
	));

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostLanguageModelTools$invokeTool"
	));

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostEmbeddings$provideEmbeddings"
	));

	assert!(super::Protocols::Is_Protocol_Wire(
		"ExtHostAiSettingsSearch$startSearch"
	));

	assert!(!super::Protocols::Is_Protocol_Wire(
		"ExtHostAuthentication$notARealMethod"
	));

	assert!(!super::Protocols::Is_Protocol_Wire(
		"ExtHostNotAProtocol$getSession"
	));

	assert!(!super::Protocols::Is_Protocol_Wire("no-dollar-sign"));
}

/// The protocol path of the shared proactor validates protocol/method pairs,
/// carries the exact invocation to the fake invoker and never runs the
/// invoker for a structural gap under `Unavailable`.
#[test]
fn protocol_proactor_validates_admits_and_preserves_invocation() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default());

		let seen = Arc::new(Mutex::new(None::<ProtocolInvocation>));

		let calls = Arc::new(AtomicUsize::new(0));

		let invoker:ProtocolInvoker = {
			let seen = seen.clone();

			let calls = calls.clone();

			Arc::new(move |invocation:ProtocolInvocation| -> InvokerFuture {
				let seen = seen.clone();

				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					*seen.lock().expect("seen lock") = Some(invocation);

					Ok(json!({ "accounts":[] }))
				})
			})
		};

		assert_eq!(
			runtime
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostAuthentication".to_string(),

						method:"$getAccounts".to_string(),

						sidecar:"cocoon-main".to_string(),

						arguments:json!(["github"]),

						request_id:Some("req-auth-1".to_string()),
					},

					invoker.clone()
				)
				.await,

			Outcome::Delivered(json!({ "accounts":[] }))
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		let recorded = seen
			.lock()
			.expect("seen lock")
			.clone()
			.expect("protocol invocation recorded");

		assert_eq!(recorded.protocol, "ExtHostAuthentication");

		assert_eq!(recorded.method, "$getAccounts");

		assert_eq!(recorded.sidecar, "cocoon-main");

		assert_eq!(recorded.arguments, json!(["github"]));

		assert_eq!(recorded.request_id.as_deref(), Some("req-auth-1"));

		assert_eq!(runtime.Metrics().gaps.Value(), 0);

		let unavailable = Runtime::New(
			Configuration::default().With_Fallback(Fallback::Unavailable),
		);

		assert_eq!(
			unavailable
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostAuthentication".to_string(),

						method:"$notAProtocolMethod".to_string(),

						sidecar:"cocoon-main".to_string(),

						arguments:json!([]),

						request_id:None,
					},

					invoker.clone()
				)
				.await,

			Outcome::Gap(ProviderGap::UnknownInvocation {
				kind:"ExtHostAuthentication".to_string(),

				method:"$notAProtocolMethod".to_string(),
			})
		);

		assert_eq!(
			unavailable
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostNotAProtocol".to_string(),

						method:"$getSession".to_string(),

						sidecar:"cocoon-main".to_string(),

						arguments:json!([]),

						request_id:None,
					},

					invoker.clone()
				)
				.await,

			Outcome::Gap(ProviderGap::Unsupported {
				kind:"ExtHostNotAProtocol".to_string(),

				reason:"protocol is not in the derived protocol catalog"
					.to_string(),
			})
		);

		assert_eq!(
			unavailable
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostAuthentication".to_string(),

						method:"$getAccounts".to_string(),

						sidecar:String::new(),

						arguments:json!([]),

						request_id:None,
					},

					invoker.clone()
				)
				.await,

			Outcome::Gap(ProviderGap::MissingExtHost {
				kind:"ExtHostAuthentication".to_string(),

				method:"$getAccounts".to_string(),

				sidecar:String::new(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);
	});
}

/// Catalogued notification methods are never admitted as protocol requests:
/// the proactor returns a non-delegable `InvalidRequest` gap and the invoker
/// never runs, even under the default `Legacy` fallback policy.
#[test]
fn protocol_proactor_rejects_notification_methods() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default());

		let calls = Arc::new(AtomicUsize::new(0));

		let invoker:ProtocolInvoker = {
			let calls = calls.clone();

			Arc::new(move |_invocation:ProtocolInvocation| -> InvokerFuture {
				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					Store::Foundation::Discard::Ack_With::Fn::<ProviderError>(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Test:ProtocolInvoker:Notification",
						),
					)
				})
			})
		};

		assert_eq!(
			runtime
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostComments".to_string(),

						method:"$deleteCommentThread".to_string(),

						sidecar:"cocoon-main".to_string(),

						arguments:json!([7]),

						request_id:None,
					},

					invoker.clone()
				)
				.await,

			Outcome::Gap(ProviderGap::InvalidRequest {
				reason:
					"protocol method $deleteCommentThread is a notification, \
				        not a request"
						.to_string(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		assert!(matches!(
			runtime
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostChatProvider".to_string(),

						method:"$onChatModelsChange".to_string(),

						sidecar:"cocoon-main".to_string(),

						arguments:Value::Null,

						request_id:None,
					},

					invoker
				)
				.await,

			Outcome::Gap(ProviderGap::InvalidRequest { .. })
		));

		assert_eq!(calls.load(Ordering::SeqCst), 0);
	});
}

/// Cancelling a protocol operation by key settles `Cancelled`, drops the
/// invoker future and routes a completion carrying the protocol key.
#[test]
fn protocol_proactor_cancellation_routes_protocol_completion() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let dropped = Arc::new(AtomicBool::new(false));

		let started = Arc::new(Semaphore::new(0));

		let invocation = ProtocolInvocation {
			protocol:"ExtHostAuthentication".to_string(),

			method:"$getSession".to_string(),

			sidecar:"cocoon-main".to_string(),

			arguments:json!(["github", ["read"], {}]),

			request_id:None,
		};

		let pending = runtime
			.Submit_Protocol(invocation, {
				let Eliminated:ProtocolInvoker =
					{
						let dropped = dropped.clone();

						let started = started.clone();

						Arc::new(move |_invocation:ProtocolInvocation| -> InvokerFuture {
				let dropped = dropped.clone();

				let started = started.clone();

				Box::pin(async move {
					let _guard = DropFlag(dropped);

					started.add_permits(1);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
					};

				Eliminated
			})
			.expect("protocol admitted");

		let key = pending.Key();

		started.acquire().await.expect("invoker started").forget();

		assert!(runtime.Cancel(key).await);

		assert_eq!(pending.Wait().await, Outcome::Cancelled);

		Eventually(|| dropped.load(Ordering::SeqCst)).await;

		Eventually(|| runtime.Metrics().cancelled.Value() == 1).await;

		let event = Next_Event(&mut completions).await;

		assert_eq!(event.outcome, Outcome::Cancelled);

		assert_eq!(event.kind, None);

		assert_eq!(event.protocol.as_deref(), Some("ExtHostAuthentication"));

		assert_eq!(event.method, "$getSession");

		assert_eq!(event.key, Some(key));
	});
}

/// A full in-flight bound rejects a second invocation without starting it and
/// the runtime recovers after settlement.
#[test]
fn bounded_in_flight_rejects_overload_and_recovers() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Max_In_Flight(1)
				.With_Timeout(Duration::from_secs(5)),
		);

		let gate = Arc::new(Semaphore::new(0));

		let started = Arc::new(Semaphore::new(0));

		let calls = Arc::new(AtomicUsize::new(0));

		let invoker:Invoker = {
			let gate = gate.clone();

			let started = started.clone();

			let calls = calls.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let gate = gate.clone();

				let started = started.clone();

				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					started.add_permits(1);

					gate.acquire().await.expect("gate permit").forget();

					Ok(json!({ "ok":true }))
				})
			})
		};

		let invocation =
			Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover");

		let first = runtime
			.Submit(invocation.clone(), invoker.clone())
			.expect("first admitted");

		let first_key = first.Key();

		started.acquire().await.expect("first started").forget();

		let rejected = runtime.Invoke(invocation, invoker).await;

		assert_eq!(
			rejected,

			Outcome::Gap(ProviderGap::Overloaded { max_in_flight:1 })
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.overloaded.Value(), 1);

		assert_eq!(metrics.gaps.Value(), 1);

		assert_eq!(metrics.operations.rejected.Value(), 1);

		assert_eq!(runtime.In_Flight(), 1);

		gate.add_permits(1);

		assert_eq!(
			first.Wait().await,

			Outcome::Delivered(json!({ "ok":true }))
		);

		Eventually(|| runtime.Metrics().delivered.Value() == 1).await;

		assert!(!runtime.Cancel(first_key).await);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.delivered.Value(), 1);

		assert_eq!(metrics.fallbacks.Value(), 0);

		assert_eq!(metrics.operations.completed.Value(), 1);

		assert_eq!(runtime.In_Flight(), 0);

		let report = runtime.Ledger_Report();

		assert_eq!(report.total, 2);

		assert_eq!(report.delivered, 1);

		assert_eq!(report.gaps, 1);
	});
}

/// One total deadline settles `TimedOut` and drops the provider future so its
/// cancellation guard fires.
#[test]
fn timeout_is_bounded_and_cancels_cooperatively() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_millis(80)),
		);

		let mut completions = runtime.Completions();

		let dropped = Arc::new(AtomicBool::new(false));

		let invoker:Invoker = {
			let dropped = dropped.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let dropped = dropped.clone();

				Box::pin(async move {
					let _guard = DropFlag(dropped);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
		};

		let invocation =
			Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover");

		let began = std::time::Instant::now();

		let outcome = runtime.Invoke(invocation, invoker).await;

		assert_eq!(outcome, Outcome::TimedOut);

		assert!(began.elapsed() < Duration::from_secs(2));

		Eventually(|| dropped.load(Ordering::SeqCst)).await;

		Eventually(|| runtime.Metrics().timed_out.Value() == 1).await;

		let event = Next_Event(&mut completions).await;

		assert_eq!(event.outcome, Outcome::TimedOut);

		assert_eq!(event.kind, Some(ProviderType::DTOProviderType::Hover));

		assert_eq!(event.method, "$provideHover");

		assert!(event.key.is_some());

		let metrics = runtime.Metrics();

		assert_eq!(metrics.timed_out.Value(), 1);

		assert_eq!(metrics.operations.timed_out.Value(), 1);

		assert_eq!(metrics.delivered.Value(), 0);
	});
}

/// Explicit cancellation by key and dropping an `Invoke` future both settle
/// `Cancelled`, drop the provider future and route one completion.
#[test]
fn cancellation_by_key_and_future_drop_is_structured() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let dropped = Arc::new(AtomicBool::new(false));

		let started = Arc::new(Semaphore::new(0));

		let invoker:Invoker = {
			let dropped = dropped.clone();

			let started = started.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let dropped = dropped.clone();

				let started = started.clone();

				Box::pin(async move {
					let _guard = DropFlag(dropped);

					started.add_permits(1);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
		};

		let invocation =
			Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover");

		let pending = runtime
			.Submit(invocation.clone(), invoker.clone())
			.expect("admitted");

		let key = pending.Key();

		started.acquire().await.expect("invoker started").forget();

		assert!(runtime.Cancel(key).await);

		assert_eq!(pending.Wait().await, Outcome::Cancelled);

		Eventually(|| dropped.load(Ordering::SeqCst)).await;

		Eventually(|| runtime.Metrics().cancelled.Value() == 1).await;

		let event = Next_Event(&mut completions).await;

		assert_eq!(event.outcome, Outcome::Cancelled);

		assert_eq!(event.kind, Some(ProviderType::DTOProviderType::Hover));

		assert_eq!(event.method, "$provideHover");

		assert_eq!(event.key, Some(key));

		// Dropping an armed Pending handle cancels cooperatively.
		let dropped_future = Arc::new(AtomicBool::new(false));

		let started2 = Arc::new(Semaphore::new(0));

		let second = runtime
			.Submit(invocation, {
				let Eliminated:Invoker = {
					let dropped_future = dropped_future.clone();

					let started2 = started2.clone();

					Arc::new(move |_invocation:Invocation| -> InvokerFuture {
						let dropped_future = dropped_future.clone();

						let started2 = started2.clone();

						Box::pin(async move {
							let _guard = DropFlag(dropped_future);

							started2.add_permits(1);

							std::future::pending::<Result<Value, ProviderError>>().await
						})
					})
				};

				Eliminated
			})
			.expect("second admitted");

		started2.acquire().await.expect("second started").forget();

		drop(second);

		Eventually(|| dropped_future.load(Ordering::SeqCst)).await;

		Eventually(|| runtime.Metrics().cancelled.Value() == 2).await;

		let metrics = runtime.Metrics();

		assert_eq!(metrics.cancelled.Value(), 2);

		assert_eq!(metrics.operations.cancelled.Value(), 2);
	});
}

/// Completion events follow settlement order and carry the generational key.
#[test]
fn completion_routing_follows_settlement_order() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default().With_Max_In_Flight(4));

		let mut completions = runtime.Completions();

		let gates = [
			Arc::new(Semaphore::new(0)),
			Arc::new(Semaphore::new(0)),
			Arc::new(Semaphore::new(0)),
		];

		let invoker:Invoker = {
			let gates = gates.clone();

			Arc::new(move |invocation:Invocation| -> InvokerFuture {
				let gates = gates.clone();

				Box::pin(async move {
					let index = invocation
						.request_id
						.as_deref()
						.expect("request id index")
						.parse::<usize>()
						.expect("numeric request id");

					gates[index].acquire().await.expect("gate permit").forget();

					Ok(json!(index))
				})
			})
		};

		let indexed = |index:usize| {
			let mut invocation =
				Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover");

			invocation.request_id = Some(index.to_string());

			invocation
		};

		let first = runtime
			.Submit(indexed(0), invoker.clone())
			.expect("first admitted");

		let second = runtime
			.Submit(indexed(1), invoker.clone())
			.expect("second admitted");

		let third =
			runtime.Submit(indexed(2), invoker).expect("third admitted");

		let keys = [first.Key(), second.Key(), third.Key()];

		// Release in reverse submit order; completions must follow settlement.
		gates[2].add_permits(1);

		assert_eq!(third.Wait().await, Outcome::Delivered(json!(2)));

		gates[0].add_permits(1);

		assert_eq!(first.Wait().await, Outcome::Delivered(json!(0)));

		gates[1].add_permits(1);

		assert_eq!(second.Wait().await, Outcome::Delivered(json!(1)));

		let mut events = Vec::new();

		for _ in 0..3 {
			events.push(Next_Event(&mut completions).await);
		}

		assert_eq!(
			events.iter().map(|event| event.key).collect::<Vec<_>>(),

			vec![Some(keys[2]), Some(keys[0]), Some(keys[1])]
		);

		assert_eq!(
			events
				.iter()
				.map(|event| event.outcome.Value().cloned())
				.collect::<Vec<_>>(),

			vec![Some(json!(2)), Some(json!(0)), Some(json!(1))]
		);

		assert!(events.iter().all(|event| {
			event.kind == Some(ProviderType::DTOProviderType::Hover)

				&& event.method == "$provideHover"
		}));

		Eventually(|| runtime.Metrics().delivered.Value() == 3).await;

		let report = runtime.Ledger_Report();

		assert_eq!(report.total, 3);

		assert_eq!(report.delivered, 3);

		assert_eq!(report.failed, 0);

		assert_eq!(report.gaps, 0);

		assert_eq!(runtime.Metrics().operations.completed.Value(), 3);

		assert_eq!(runtime.In_Flight(), 0);
	});
}

/// Missing provider/ext-host is structured under `Unavailable`, delegated to
/// the existing path under `Legacy`, and a failure is never an empty `Ok`.
#[test]
fn missing_provider_and_ext_host_are_structured_or_delegated() {

	Shared::Get().block_on(async {
		let unavailable = Runtime::New(
			Configuration::default().With_Fallback(Fallback::Unavailable),
		);

		let calls = Arc::new(AtomicUsize::new(0));

		let counting_invoker:Invoker = {
			let calls = calls.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					Ok(json!("delegated"))
				})
			})
		};

		let mut missing_sidecar =
			Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover");

		missing_sidecar.sidecar = String::new();

		let outcome = unavailable
			.Invoke(missing_sidecar.clone(), counting_invoker.clone())
			.await;

		assert_eq!(
			outcome,

			Outcome::Gap(ProviderGap::MissingExtHost {
				kind:"Hover".to_string(),

				method:"$provideHover".to_string(),

				sidecar:String::new(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		assert_eq!(unavailable.Metrics().gaps.Value(), 1);

		assert!(outcome.Into_Result().is_err());

		assert!(
			unavailable.MissingProvider(ProviderType::DTOProviderType::Hover).is_err()
		);

		assert_eq!(unavailable.Metrics().gaps.Value(), 2);

		assert_eq!(
			unavailable.ReportMissingProvider(ProviderType::DTOProviderType::Hover),

			Outcome::Gap(ProviderGap::MissingProvider {
				kind:"Hover".to_string()
			})
		);

		assert!(matches!(
			unavailable.Invoke(Kind_Invocation(
			ProviderType::DTOProviderType::InlineEdit,

			"$provideInlineEdit",
		), counting_invoker.clone()).await,

			Outcome::Gap(ProviderGap::Unsupported { ref kind, .. })
				if kind.as_str() == "InlineEdit"
		));

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		assert_eq!(
			unavailable
				.Invoke(
					Kind_Invocation(
						ProviderType::DTOProviderType::Hover,

						"$provideNotHover"
					),

					counting_invoker.clone()
				)
				.await,

			Outcome::Gap(ProviderGap::UnknownInvocation {
				kind:"Hover".to_string(),

				method:"$provideNotHover".to_string(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		let failing:Invoker =
			Arc::new(|_invocation:Invocation| -> InvokerFuture {
				Box::pin(async move {
					Err(ProviderError::Forward {
						description:"ext host unreachable".to_string(),
					})
				})
			});

		let outcome = unavailable
			.Invoke(
				Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover"),

				failing,
			)
			.await;

		assert_eq!(
			outcome,

			Outcome::Failed(ProviderError::Forward {
				description:"ext host unreachable".to_string(),
			})
		);

		assert!(outcome.Into_Result().is_err());

		// A real JSON null reply is Delivered, not a gap.
		let null_outcome = Outcome::Delivered(Value::Null);

		assert!(null_outcome.Is_Delivered());

		assert!(matches!(null_outcome.Into_Result(), Ok(Value::Null)));

		assert!(Outcome::TimedOut.Into_Result().is_err());

		assert!(Outcome::Cancelled.Into_Result().is_err());

		let legacy =
			Runtime::New(Configuration::default().With_Fallback(Fallback::Legacy));

		assert_eq!(
			legacy.Invoke(missing_sidecar, counting_invoker).await,

			Outcome::Delivered(json!("delegated"))
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		assert_eq!(legacy.Metrics().fallbacks.Value(), 1);

		assert_eq!(legacy.Metrics().gaps.Value(), 1);

		assert!(legacy.MissingProvider(ProviderType::DTOProviderType::Hover).is_ok());

		assert_eq!(legacy.Metrics().gaps.Value(), 2);

		assert_eq!(
			legacy.ReportMissingProvider(ProviderType::DTOProviderType::Hover),

			Outcome::Gap(ProviderGap::MissingProvider {
				kind:"Hover".to_string()
			})
		);
	});
}

/// `FileDecoration` is admitted for `$provideFileDecoration` under both
/// `Fallback::Unavailable` and the default `Legacy` policy instead of being
/// rejected as `ProviderGap::Unsupported`; the invoker runs and delivers, and
/// a missing provider under `Unavailable` is reported as `MissingProvider`.
#[test]
fn file_decoration_is_admitted_under_unavailable_and_legacy() {

	Shared::Get().block_on(async {
		for policy in [Fallback::Unavailable, Fallback::Legacy] {
			let runtime = Runtime::New(Configuration::default().With_Fallback(policy));

			let calls = Arc::new(AtomicUsize::new(0));

			let invoker:Invoker = {
				let calls = calls.clone();

				Arc::new(move |_invocation:Invocation| -> InvokerFuture {
					let calls = calls.clone();

					Box::pin(async move {
						calls.fetch_add(1, Ordering::SeqCst);

						Ok(json!({ "badge":"!", "propagate":true }))
					})
				})
			};

			let invocation = Kind_Invocation(
				ProviderType::DTOProviderType::FileDecoration,

				"$provideFileDecoration",
			);

			assert_eq!(
				runtime
					.Submit(invocation.clone(), invoker.clone())
					.expect("file decoration invocation admitted")
					.Wait()
					.await,

				Outcome::Delivered(json!({ "badge":"!", "propagate":true }))
			);

			assert_eq!(calls.load(Ordering::SeqCst), 1);

			assert_eq!(runtime.Metrics().gaps.Value(), 0);

			assert_eq!(
				runtime.Invoke(invocation, invoker).await,

				Outcome::Delivered(json!({ "badge":"!", "propagate":true }))
			);

			assert_eq!(calls.load(Ordering::SeqCst), 2);
		}

		let unavailable = Runtime::New(
			Configuration::default().With_Fallback(Fallback::Unavailable),
		);

		assert_eq!(
			unavailable
				.ReportMissingProvider(ProviderType::DTOProviderType::FileDecoration),

			Outcome::Gap(ProviderGap::MissingProvider {
				kind:"FileDecoration".to_string()
			})
		);

		assert!(
			unavailable
				.MissingProvider(ProviderType::DTOProviderType::FileDecoration)
				.is_err()
		);
	});
}

/// Retryable transient failures retry up to the bound and settle `Degraded`
/// for a best-effort policy, with retry/degrade counters and ledger entries.
#[test]
fn retries_degrade_and_metrics_are_accounted() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default().With_Attempts(
			2,

			Duration::from_millis(1),

			true,
		));

		let attempts = Arc::new(AtomicUsize::new(0));

		let transient:Invoker = {
			let attempts = attempts.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let attempts = attempts.clone();

				Box::pin(async move {
					attempts.fetch_add(1, Ordering::SeqCst);

					Err(ProviderError::Transient {
						description:"try again".to_string(),
					})
				})
			})
		};

		assert_eq!(
			runtime
				.Invoke(
					Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover"),

					transient,
				)
				.await,

			Outcome::Degraded(ProviderError::Transient {
				description:"try again".to_string(),
			})
		);

		assert_eq!(attempts.load(Ordering::SeqCst), 2);

		Eventually(|| runtime.Metrics().degraded.Value() == 1).await;

		let metrics = runtime.Metrics();

		assert_eq!(metrics.degraded.Value(), 1);

		assert_eq!(metrics.operations.degraded.Value(), 1);

		assert_eq!(metrics.operations.retries.Value(), 1);

		assert_eq!(metrics.operations.submitted.Value(), 1);

		let report = runtime.Ledger_Report();

		assert_eq!(report.degraded, 1);

		assert_eq!(report.total, 1);

		let strict = Runtime::New(Configuration::default().With_Attempts(
			2,

			Duration::ZERO,

			false,
		));

		let failing:Invoker =
			Arc::new(|_invocation:Invocation| -> InvokerFuture {
				Box::pin(async move {
					Err(ProviderError::Transient {
						description:"still failing".to_string(),
					})
				})
			});

		assert_eq!(
			strict
				.Invoke(
					Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover"),

					failing,
				)
				.await,

			Outcome::Failed(ProviderError::Transient {
				description:"still failing".to_string(),
			})
		);

		Eventually(|| strict.Metrics().failed.Value() == 1).await;

		assert_eq!(strict.Metrics().operations.retries.Value(), 1);
	});
}

/// The process-wide runtime is a single shared instance on the shared Tokio
/// runtime and delivers through its proactor.
#[test]
fn shared_runtime_is_process_wide() {

	let first = Runtime::Shared();

	assert!(std::ptr::eq(first, Runtime::Shared()));

	Shared::Get().block_on(async {
		let delivered_before = first.Metrics().delivered.Value();

		assert_eq!(
			first
				.Invoke(
					Kind_Invocation(ProviderType::DTOProviderType::Hover, "$provideHover"),

					Immediate_Invoker(json!({ "shared":true })),
				)
				.await,

			Outcome::Delivered(json!({ "shared":true }))
		);

		Eventually(|| first.Metrics().delivered.Value() > delivered_before).await;

		assert!(first.Metrics().delivered.Value() > delivered_before);
	});
}

/// The facts-derived provider catalog projects into the canonical
/// `Container<SurfaceKind>` rows and their measurement.
#[test]
fn provider_catalog_projects_into_surface_descriptor_rows() {

	let catalog = Catalog::Current();

	let providers = crate::Generated_Transport_SurfaceDescriptor::By_Family(
		"LanguageFeaturesProvider",
	);

	let protocols = crate::Generated_Transport_SurfaceDescriptor::By_Family(
		"LanguageFeaturesProtocol",
	);

	let mut rows = providers.clone();

	rows.extend(protocols.clone());

	assert!(!providers.is_empty());

	assert!(!protocols.is_empty());

	assert_eq!(rows.len(), providers.len() + protocols.len());

	let hover = providers
		.iter()
		.find(|row| row.Body.Member == "Hover")
		.expect("hover row");

	assert_eq!(hover.NoticeID, "Provider:LanguageFeatures.Hover");

	assert_eq!(hover.Body.Kind, Common::Surface::Kind::Enum::Provider);

	assert_eq!(
		hover.Body.Pattern,

		Common::Surface::Pattern::Enum::ProviderRegistration
	);

	assert_eq!(hover.Body.Owner, "Mountain");

	assert_eq!(hover.Body.Capability, "LanguageFeatures");

	assert_eq!(hover.Body.Codec, "Hosted::Boundary");

	assert_eq!(hover.Body.Guard, "OwnerGate");

	assert_eq!(hover.Body.ReplyPolicy, "Reply");

	assert_eq!(hover.Body.SessionScope, "Session");

	assert_eq!(
		hover.Body.Verification,

		Common::Surface::State::Verification::Enum::Static
	);

	assert!(hover.Body.TypeSignature.contains("$provideHover"));

	let expected_tier = crate::Generated_FeatureCore_ServicePlan::Find(
		"LanguageFeatures",
	)
	.map(|row| row.TierDefault.to_string())
	.unwrap_or_else(|| String::from("Mountain"));

	assert_eq!(hover.Body.Tier, expected_tier);

	for row in &rows {
		Common::Surface::Validate::Notice_Row(row).expect("validate");
	}

	for descriptor in catalog.descriptors() {
		assert!(
			providers.iter().any(|row| row.Body.Member == descriptor.label),

			"generated Provider row for {}",

			descriptor.label
		);
	}

	let bodies:Vec<Common::Surface::Descriptor::Struct> =
		rows.iter().map(|row| row.Body.clone()).collect();

	let measured = Common::Surface::Measurement::Struct::Count(&bodies);

	assert_eq!(measured.Total, rows.len());

	assert_eq!(measured.ByKind.values().sum::<usize>(), rows.len());
}

/// Negative control: the SurfaceDescriptor gate refuses a row whose id is not
/// the canonical address or whose kind/pattern pair breaks the primitive.
#[test]
fn surface_descriptor_gate_refuses_a_hand_written_bridge_row() {

	let mut rows = crate::Generated_Transport_SurfaceDescriptor::By_Family(
		"LanguageFeaturesProvider",
	);

	let Some(first) = rows.first_mut() else {
		return;
	};

	let mut forged = first.clone();

	forged.NoticeID = format!("HandWritten:{}", forged.Body.Member);

	forged.Body.ID = forged.NoticeID.clone();

	assert!(Common::Surface::Validate::Notice_Row(&forged).is_err());

	first.Body.Codec = String::new();

	assert!(Common::Surface::Validate::Notice_Row(first).is_err());
}

/// The legacy snake-case provider registration wires are derived from the
/// generated `SurfaceDescriptor` Provider rows: every derived wire maps back
/// to its kind, and unknown wires are refused.
#[test]
fn provider_registration_wires_are_derived() {

	use crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::Registration;

	let rows = crate::Generated_Transport_SurfaceDescriptor::By_Family(
		"LanguageFeaturesProvider",
	);

	assert!(!rows.is_empty());

	for row in &rows {
		let wire = format!(
			"register_{}_provider",

			row.Body.Member
				.chars()
				.flat_map(|ch| {
					if ch.is_ascii_uppercase() {
						vec!['_', ch.to_ascii_lowercase()]
					} else {
						vec![ch]
					}
				})
				.collect::<String>()
		);

		if let Some(kind) = Registration::Provider(&wire) {
			assert!(Registration::Is_Provider_Wire(&wire));

			assert_eq!(format!("{kind:?}"), row.Body.Member);
		}
	}

	assert!(Registration::Is_Provider_Wire("register_task_provider"));

	assert!(!Registration::Is_Provider_Wire("register_not_a_provider"));

	assert!(!Registration::Is_Provider_Wire("hover"));

	assert_eq!(Registration::Provider("register_not_a_provider"), None);

	assert_eq!(Registration::Provider(""), None);
}
