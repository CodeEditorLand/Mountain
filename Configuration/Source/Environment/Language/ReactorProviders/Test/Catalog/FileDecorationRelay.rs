//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Catalog::FileDecorationRelay: catalog_derives_file_decoration_relay_kind

/// `FileDecoration` is a relay-derived provider kind: its invocation
/// `$provideFileDecoration` is declared on `ExtHostDecorations` by the
/// generated transport manifest rather than on the generated
/// `ExtHostLanguageFeaturesShape` table, its registration wire is derived
/// from the generated `window` API surface, and the registration API row maps
/// to the kind.
#[test]
fn Fn() {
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
			wire: "registerFileDecorationProvider",
			table: "GeneratedProviderSurface",
			generated_surface: None,
		}]
	);

	let api = catalog
		.api("window.registerFileDecorationProvider")
		.expect("file decoration API row");

	assert_eq!(
		api.provider_kind,
		Some(ProviderType::DTOProviderType::FileDecoration)
	);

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

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Routing::Policy::Policy;
use Reactor::Routing::Route::Route as RoutingRoute;

use crate::Environment::Language::ReactorProviders::Providers::{
	Catalog::Catalog,
	RegistrationWire::RegistrationWire,
};