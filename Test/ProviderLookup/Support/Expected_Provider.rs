//! # LibraryMountain::Test::ProviderLookup::Support::Expected_Provider: shared test helper

/// The provider a row resolves to: the authored override under
/// `Surface_Override`, else the generated row.
pub fn Fn(Surface:&str, Generated:&'static str) -> &'static str {

	#[cfg(feature = "Surface_Override")]
	if let Some(&Row) = OverrideSurfaces::Rows()
		.iter()
		.find(|Row| Row.Body.Member == Surface)

	{
		return Row.Body.Provider.as_str();
	}

	Generated
}

use crate::OverrideSurfaces;
