//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Matches: language-model method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true only for the live `startAISettingsSearch`
//!   AI-settings-search trigger. Every other language-model wire method was
//!   refused by the generated MainThread ownership gate
//!   (`MountainForward=false`) and removed from this predicate.
//!
//! ## Limits
//!
//! - Reads only the fixed live method set; no effect construction.

/// Returns whether `MethodName` belongs to the language-model family.
pub fn Fn(MethodName: &str) -> bool {
	matches!(MethodName, "startAISettingsSearch")
}
