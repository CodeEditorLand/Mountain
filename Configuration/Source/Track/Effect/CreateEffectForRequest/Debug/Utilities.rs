//! # CreateEffectForRequest::Debug::Utilities: shared debugger helpers
//!
//! ## Contract
//!
//! - `URIText::Fn(&Value) -> String`: reads a URI-shaped value (bare string or
//!   `URIComponents` object) into its string form, reassembling component
//!   objects as `scheme://authority/path?query#fragment`.
//! - `KeyText::Fn(&Value) -> String`: reads a handle-ish value (string, number
//!   or object) into its string form.
//! - `AdapterSessionID::Fn(&ApplicationRunTime, &Value) -> String`: resolves an
//!   inline-adapter handle to the session id that owns it, falling back to the
//!   raw handle text for an unknown adapter.
//! - `NowMillis::Fn() -> u64`: current wall-clock time in milliseconds since
//!   the Unix epoch.
//!
//! ## Limits
//!
//! - Pure helpers; they hold no state and never log or persist values.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// URI-shaped value reader.
#[path = "Utilities/URIText.rs"]
pub mod URIText;

/// Handle-ish value reader.
#[path = "Utilities/KeyText.rs"]
pub mod KeyText;

/// Inline-adapter handle resolver.
#[path = "Utilities/AdapterSessionID.rs"]
pub mod AdapterSessionID;

/// Wall-clock milliseconds.
#[path = "Utilities/NowMillis.rs"]
pub mod NowMillis;
