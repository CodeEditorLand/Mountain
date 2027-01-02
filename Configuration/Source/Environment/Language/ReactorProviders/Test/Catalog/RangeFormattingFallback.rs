//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Catalog::RangeFormattingFallback: catalog_maps_range_formatting_and_generated_feature_fallback

/// A registration API whose snake-case wire ends in lowercase `_provider`
/// maps to its kind after case-insensitive suffix normalization, and kinds
/// omitted by `ILanguageFeaturesService` fall back to exact surface
/// rows.
#[test]
fn Fn() {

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

use Common::LanguageFeature::DTO::ProviderType;

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
