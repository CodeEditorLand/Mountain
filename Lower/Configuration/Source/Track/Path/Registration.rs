//! # Track::Path::Registration: the generated registration table relative to Mountain's root.
//!
//! ## Contract
//!
//! - `Const`: the generated language-feature surface file that owns the legacy
//!   snake-case provider registration table (`Const: &[(&str,
//!   ProviderType::DTOProviderType)]`), written by `Maintain Codegen
//!   LanguageFeatureSurface` from upstream VS Code facts and the owned legacy
//!   wire policy; `LanguageFeatures/Registration.rs` re-exports the same table.
//!
//! ## Limits
//!
//! - Only the generated table is read; no hand registration table exists.

/// The generated language-feature surface file holding the registration table,
/// relative to Mountain's root.
pub const Const: &str =
	"Configuration/Generated/Surface/ILanguageFeaturesService.rs";
