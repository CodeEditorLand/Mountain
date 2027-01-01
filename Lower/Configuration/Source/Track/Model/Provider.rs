//! # Track::Model::Provider: one language-feature registration

//! ## Contract
//!
//! - `ModelProvider`: one registration mapping - the wire method name, the
//!   provider kind it selects, and the helper that realises the registration.
//! - `MUST` keep the wire name and provider kind in separate fields: the kind
//!   is read from the registration table, never derived from the wire name
//!   (mechanism: separate `Wire` and `Provider` fields).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Table` fills the rows from
//!   `REGISTRATION` and `Generate` lowers them into the lookup.
//! - Does not validate that `Provider` names an existing
//!   `ProviderType::DTOProviderType` variant or that `Realization` names an
//!   existing helper: both are plain `String` fields.

/// One registration mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelProvider {
	/// The wire method name.
	pub Wire: String,

	/// The provider kind.
	pub Provider: String,

	/// The helper that realises it.
	pub Realization: String,
}
