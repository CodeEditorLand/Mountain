//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::URI: URI and URI-opener helpers
//!
//! ## Contract
//!
//! - `URIText::Fn(&Value) -> String`: reads a URI-shaped value (bare string or
//!   `URIComponents` object) into its canonical string form.
//! - `URIAt::Fn(&Value, usize) -> String`: reads the positional argument at
//!   `Index` as a URI string through `URIText::Fn`.
//! - `URIOpenerSchemesOf::Fn(&Value) -> Vec<String>`: normalizes an
//!   external-URI-opener schemes parameter into lowercase, deduplicated,
//!   non-empty scheme names.
//! - `URIOpenerExtensionIDOf::Fn(&Value) -> String`: reads an extension
//!   identifier (`"id"` or `{ "value": "id" }`) as text.
//! - `URIOpenerPriorityOf::Fn(&Value) -> Option<i64>`: reads an optional
//!   numeric priority from an opener `options` object.
//! - `MirrorExternalURIOpener::Fn(&Arc<ApplicationRunTime>, &[String], &str,
//!   &str)`: mirrors one opener registration into the legacy scheme-keyed
//!   `Feature.ExternalURIOpeners` index.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// URI text reader.
#[path = "URI/URIText.rs"]
pub mod URIText;

/// Positional URI reader.
#[path = "URI/URIAt.rs"]
pub mod URIAt;

/// Opener scheme normalizer.
#[path = "URI/URIOpenerSchemesOf.rs"]
pub mod URIOpenerSchemesOf;

/// Opener extension id reader.
#[path = "URI/URIOpenerExtensionIDOf.rs"]
pub mod URIOpenerExtensionIDOf;

/// Opener priority reader.
#[path = "URI/URIOpenerPriorityOf.rs"]
pub mod URIOpenerPriorityOf;

/// Legacy opener mirror.
#[path = "URI/MirrorExternalURIOpener.rs"]
pub mod MirrorExternalURIOpener;
