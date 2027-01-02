//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Catalog::DescriptorsAndGaps: catalog_derives_provider_descriptors_and_gaps

/// Provider descriptors, API rows, plan coverage and gaps derive from facts.
#[test]
fn Fn() {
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
		api: "lm.registerMcpServerDefinitionProvider".to_string(),
	}));

	assert!(summary.has_gap(&Gap::ProviderKindWithoutInvocation {
		kind: "InlineEdit".to_string(),
	}));

	assert!(summary.has_gap(&Gap::ProviderKindWithoutInvocation {
		kind: "MappedEdits".to_string(),
	}));

	assert!(!summary.has_gap(&Gap::ProviderKindWithoutFeatureSurface {
		kind: "WorkspaceSymbol".to_string(),
	}));

	assert!(summary.has_gap(&Gap::FeatureSurfaceNotInSchema {
		kind: "NewSymbolNames".to_string(),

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
			.descriptor(
				ProviderType::DTOProviderType::DocumentRangeSemanticTokens
			)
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
		kind: "CallHierarchy".to_string(),
	}));

	let inline = catalog
		.descriptor(ProviderType::DTOProviderType::InlineEdit)
		.expect("inline edit descriptor");

	assert!(inline.primary_invocation.is_none());

	assert!(inline.gaps.contains(&Gap::ProviderKindWithoutInvocation {
		kind: "InlineEdit".to_string(),
	}));

	let hover_api =
		catalog.api("languages.registerHoverProvider").expect("hover API row");

	assert_eq!(
		hover_api.provider_kind,
		Some(ProviderType::DTOProviderType::Hover)
	);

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
		summary.capability_coverage.available
			+ summary.capability_coverage.missing,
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

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Routing::Policy::Policy;
use Reactor::Routing::Route::Route as RoutingRoute;

use crate::Environment::Language::ReactorProviders::Providers::{
	Catalog::Catalog,
	Gap::Gap,
};