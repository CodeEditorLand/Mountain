//! # Mountain::RPC::CocoonService::Extension: extension handlers
//!
//! ## What this is
//!
//! Extension-domain handlers for `CocoonService`: `GetAllExtensions::Fn`,
//! `GetConfiguration::Fn` and `GetExtension::Fn`; it declares all three
//! children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   extension lookup.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetAllExtensions handler: retrieves all installed extensions.
pub mod GetAllExtensions;

/// GetConfiguration handler: retrieves extension-specific configuration.
pub mod GetConfiguration;

/// GetExtension handler: retrieves a single extension by identifier.
pub mod GetExtension;
