//! # LibraryMountain::ExtensionManagement::Gallery::API::Translation: gallery translation assets
//!
//! ## Contract
//!
//! - `CoreTranslation::Fn(<Identifier>, <Version>, <TargetPlatform>,
//!   <Language>, <Options>) -> Result<Option<Value>, String>`: looks up the
//!   requested locale's `Microsoft.VisualStudio.Code.Translation.<LOCALE>`
//!   asset on the identifier's gallery row (through the existing
//!   `Query_With_Options` owner), fetches its URL and answers the parsed
//!   translation JSON, or `None` when the row, asset, fetch or parse is
//!   unavailable.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the function.

/// Core-translation asset lookup for the gallery channel.
pub mod CoreTranslation;
