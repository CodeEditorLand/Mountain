//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Catalog::MainThreadRegistrationWires: catalog_derives_all_main_thread_registration_wires

/// Every generated camelCase `MainThreadLanguageFeaturesShape` registration
/// wire is attached to exactly one provider kind, including the wires whose
/// upstream names differ from their provider kind labels.
#[test]
fn Fn() {
	let catalog = Catalog::Current();

	let mut wires: Vec<&str> = Vec::new();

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
	assert_eq!(
		Sorted.len(),
		wires.len(),
		"duplicate main-thread registration wire"
	);

	for (kind, wire) in [
		(
			ProviderType::DTOProviderType::CodeAction,
			"registerCodeActionSupport",
		),
		(ProviderType::DTOProviderType::Color, "registerDocumentColorProvider"),
		(
			ProviderType::DTOProviderType::Completion,
			"registerCompletionsProvider",
		),
		(
			ProviderType::DTOProviderType::DocumentDropEdit,
			"registerDocumentOnDropEditProvider",
		),
		(
			ProviderType::DTOProviderType::DocumentFormatting,
			"registerDocumentFormattingSupport",
		),
		(
			ProviderType::DTOProviderType::DocumentPasteEdit,
			"registerPasteEditProvider",
		),
		(
			ProviderType::DTOProviderType::DocumentRangeSemanticTokens,
			"registerDocumentRangeSemanticTokensProvider",
		),
		(
			ProviderType::DTOProviderType::InlineCompletion,
			"registerInlineCompletionsSupport",
		),
		(
			ProviderType::DTOProviderType::WorkspaceSymbol,
			"registerNavigateTypeSupport",
		),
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

use Common::LanguageFeature::DTO::ProviderType;

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
