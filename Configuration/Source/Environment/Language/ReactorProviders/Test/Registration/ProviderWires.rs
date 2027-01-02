//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Registration::ProviderWires: provider_registration_wires_are_derived

/// The legacy snake-case provider registration wires are derived from the
/// generated `SurfaceDescriptor` Provider rows: every derived wire maps back
/// to its kind, and unknown wires are refused.
#[test]
fn Fn() {
	use crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::Registration;

	let rows = crate::Generated_Transport_SurfaceDescriptor::By_Family(
		"LanguageFeaturesProvider",
	);

	assert!(!rows.is_empty());

	for row in &rows {
		let wire = format!(
			"register_{}_provider",
			row.Body
				.Member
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
