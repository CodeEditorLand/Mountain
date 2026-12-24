//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Uri: URI and URI-opener helpers
//!
//! ## Contract
//!
//! - `URIText::Fn(&Value) -> String`: reads a URI-shaped value (bare string or
//!   `UriComponents` object) into its canonical string form.
//! - `URIAt::Fn(&Value, usize) -> String`: reads the positional argument at
//!   `Index` as a URI string through `URIText::Fn`.
//! - `UriOpenerSchemesOf::Fn(&Value) -> Vec<String>`: normalizes an
//!   external-URI-opener schemes parameter into lowercase, deduplicated,
//!   non-empty scheme names.
//! - `UriOpenerExtensionIDOf::Fn(&Value) -> String`: reads an extension
//!   identifier (`"id"` or `{ "value": "id" }`) as text.
//! - `UriOpenerPriorityOf::Fn(&Value) -> Option<i64>`: reads an optional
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
pub mod URIText;

/// Positional URI reader.
pub mod URIAt;

/// Opener scheme normalizer.
pub mod UriOpenerSchemesOf;

/// Opener extension id reader.
pub mod UriOpenerExtensionIDOf;

/// Opener priority reader.
pub mod UriOpenerPriorityOf;

/// Legacy opener mirror.
pub mod MirrorExternalURIOpener;
