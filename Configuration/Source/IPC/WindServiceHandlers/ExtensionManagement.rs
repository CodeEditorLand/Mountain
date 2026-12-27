//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement: extension and language channel index
//!
//! ## Contract
//!
//! - `MUST` declare the extension-management handlers (`Extension`,
//!   `ExtensionHost`, `ExtensionLock`, `Extensions`,
//!   `ExtensionGalleryManifest`, `Grove`, `Cocoon`) and the language handlers
//!   (`LanguageFeatures`, `LanguagePacks`, `LanguageDetection`,
//!   `ExtensionTipsService`, `SharedWebContentExtractor`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Cocoon;

pub mod Extension;

pub mod ExtensionGalleryManifest;

pub mod ExtensionHost;

pub mod ExtensionLock;

pub mod Extensions;

/// Opt-in `ReactorExtensionState`: bounded single-flight extension
/// install/download proactor (runtime-gated by
/// `LAND_EXTENSION_INSTALL_PROACTOR`; legacy handlers stay the default).
#[cfg(feature = "ReactorExtensionState")]
pub mod InstallProactor;

/// Extension tips channel (`extensionTipsService`).
pub mod ExtensionTipsService;

/// Grove service registry commands (`grove:registerService`, ...).
pub mod Grove;

/// Language detection channel (`languageDetection`).
pub mod LanguageDetection;

/// Sky language-feature bridge (`language:provide*`, `language:prepareRename`).
pub mod LanguageFeatures;

/// Language pack channel (`languagePacks`).
pub mod LanguagePacks;

/// Shared web content extractor channel (`sharedWebContentExtractor`).
pub mod SharedWebContentExtractor;
