//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::Aggregation: registration metadata aggregation leaves
//!
//! Router for the metadata aggregation and signature/trigger leaves; each child
//! owns one helper.

/// NumberOf.
#[path = "NumberOf.rs"]
pub mod NumberOf;

/// RegistrationMetadata.
#[path = "RegistrationMetadata.rs"]
pub mod RegistrationMetadata;

/// SignatureMetadataOf.
#[path = "SignatureMetadataOf.rs"]
pub mod SignatureMetadataOf;

/// TriggerCharactersOf.
#[path = "TriggerCharactersOf.rs"]
pub mod TriggerCharactersOf;
