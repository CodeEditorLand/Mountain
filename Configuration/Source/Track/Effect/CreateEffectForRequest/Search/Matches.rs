//! # CreateEffectForRequest::Search::Matches: search method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `findFiles`, `findTextInFiles`,
//!   `Search.TextSearch` and the MainThread search-result/provider methods
//!   (`handleFileMatch`, `handleTextMatch`, `handleKeywordResult`,
//!   `handleTelemetry`, `registerFileSearchProvider`,
//!   `registerTextSearchProvider`, `registerAITextSearchProvider`).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `findFiles`, `findTextInFiles` or
/// `Search.TextSearch`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Search").contains(&MethodName)
}
