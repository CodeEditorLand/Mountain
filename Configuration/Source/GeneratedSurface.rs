//! # LibraryMountain::GeneratedSurface: generated language-feature surface rows compiled in every build
//!
//! ## Contract
//!
//! - `LanguageFeatureSurface`: includes
//!   `Configuration/Generated/Surface/ILanguageFeaturesService.rs` (written by
//!   `Maintain Codegen LanguageFeatureSurface`) in every build so the derived
//!   legacy snake-case registration wire table (`Const: &[(wire,
//!   ProviderType::DTOProviderType)]`) is available without the
//!   `Surface_Generated` feature; the generated surface functions stay
//!   `#[cfg(feature = "Surface_Generated")]`.
//! - `MUST NOT` edit the generated file by hand: `Maintain Codegen
//!   LanguageFeatureSurface` owns it.
//!
//! ## Limits
//!
//! - Only the generated file is included here; the `Surface_Generated` map
//!   functions are also reachable through `crate::Generated`.

/// Generated language-feature surface map and legacy registration wire table.
pub mod LanguageFeatureSurface {
	use Common::LanguageFeature::DTO::ProviderType;

	include!("../Generated/Surface/ILanguageFeaturesService.rs");
}
