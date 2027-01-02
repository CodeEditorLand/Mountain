//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Surface::DescriptorRows: provider_catalog_projects_into_surface_descriptor_rows

/// The facts-derived provider catalog projects into the canonical
/// `Container<SurfaceKind>` rows and their measurement.
#[test]
fn Fn() {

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

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
