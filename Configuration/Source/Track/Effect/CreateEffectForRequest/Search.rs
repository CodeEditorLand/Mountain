//! # CreateEffectForRequest::Search: the search methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `findFiles`, `findTextInFiles`,
//!   `Search.TextSearch` and the MainThread search-result/provider methods
//!   (`handleFileMatch`, `handleTextMatch`, `handleKeywordResult`,
//!   `handleTelemetry`, `registerFileSearchProvider`,
//!   `registerTextSearchProvider`, `registerAITextSearchProvider`).
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `findTextInFiles` and `Search.TextSearch` MUST call the search provider's
//!   `TextSearch`; `findFiles` MUST call
//!   `WorkspaceProvider::FindFilesInWorkSpace` and return an empty array for a
//!   null pattern.
//! - `findFiles` MUST default `useIgnoreFiles` to `true` and `followSymlinks`
//!   to `false`.
//! - `handleFileMatch`, `handleTextMatch` and `handleKeywordResult` emit
//!   `sky://search/progress` with the session batch; `handleFileMatch` and
//!   `handleTextMatch` also record the batch in the active reverse-bridged
//!   provider-invocation collector
//!   (`WorkspaceProvider::Search::Session::RecordSearchBatch::Fn`) before
//!   emitting, so `InvokeFileSearchProvider`/`InvokeTextSearchProvider` return
//!   the streamed results; `handleTelemetry` logs;
//!   `registerFileSearchProvider`/`registerTextSearchProvider`/
//!   `registerAITextSearchProvider` store the handle, scheme and sidecar in the
//!   `MainThread.Services` search-provider registries through the workspace
//!   provider instead of only acknowledging.
//! - Refuses any other method with `Matches::Fn == false` and `CreateEffect::Fn
//!   == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not implement a search engine; it delegates to the providers.
//! - `findFiles` accepts only the object, array or bare-pattern call shapes.
//! - Provider unregistration (`$unregisterProvider`) is routed by the
//!   GenericRequest Dispatcher to the file-system unregister atom, so these
//!   registries are not pruned by this module.
//! - Provider registrations record the default `cocoon-main` sidecar because
//!   the Track effect receives no sidecar identifier.

#[path = "Search/Matches.rs"]
pub mod Matches;

#[path = "Search/CreateEffect.rs"]
pub mod CreateEffect;
