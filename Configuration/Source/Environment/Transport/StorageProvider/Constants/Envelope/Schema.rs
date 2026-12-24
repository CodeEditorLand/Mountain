//! # LibraryMountain::Environment::Transport::StorageProvider::Constants::Envelope::Schema: envelope schema leaves
//!
//! Router for the schema version and reserved-prefix constants; each child owns
//! one constant.

/// CurrentSchemaVersion.
#[path = "CurrentSchemaVersion.rs"]
pub mod CurrentSchemaVersion;

/// ReservedPrefix.
#[path = "ReservedPrefix.rs"]
pub mod ReservedPrefix;

/// SchemaVersionField.
#[path = "SchemaVersionField.rs"]
pub mod SchemaVersionField;
