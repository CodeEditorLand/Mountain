//! Extension-domain handlers for `CocoonService`.
//! `GetAllExtensions::Fn`, `GetConfiguration::Fn`, `GetExtension::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetAllExtensions handler: retrieves all installed extensions.
pub mod GetAllExtensions;

/// GetConfiguration handler: retrieves extension-specific configuration.
pub mod GetConfiguration;

/// GetExtension handler: retrieves a single extension by identifier.
pub mod GetExtension;
