//! # LibraryMountain::Environment::Transport::StorageProvider::Constants::Envelope: envelope constant categories
//!
//! ## Categories
//!
//! - `Compression` groups the compression envelope constants:
//!   `CompressedEnvelopeField`, `CompressionVersion` and
//!   `CompressionVersionField`.
//! - `Protection` groups the encryption, expiry and sensitive-key constants:
//!   `EncryptedEnvelopeField`, `ExpiryEnvelopeField`, `ExpiryValueField` and
//!   `SensitiveKeyMarkers`.
//! - `Schema` groups the schema version and reserved-prefix constants:
//!   `CurrentSchemaVersion`, `ReservedPrefix` and `SchemaVersionField`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`Envelope::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Compression;

pub mod Protection;

pub mod Schema;

pub use Compression::*;

pub use Protection::*;

pub use Schema::*;
