//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::OpenURI::IsExternalOpenScheme: external scheme predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for schemes `env.openExternal` sends to
//!   the OS opener instead of the editor; delegates to
//!   `Common::URI::Scheme::Capability::ExternalOpen`.
//!
//! ## Limits
//!
//! - Case-sensitive; the caller lowercases the scheme first.

/// External schemes `env.openExternal` sends to the OS opener instead of the
/// editor; `file`, `untitled` and other schemes stay on the editor route.
pub fn Fn(Scheme:&str) -> bool {

	Common::URI::Scheme::Capability::ExternalOpen(Scheme)
}
