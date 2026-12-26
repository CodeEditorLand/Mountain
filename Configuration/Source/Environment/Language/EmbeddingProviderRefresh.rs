//! # LibraryMountain::Environment::Language::EmbeddingProviderRefresh: detached embedding model-set refresh after a synchronous prune
//!
//! ## Contract
//!
//! - `Schedule::Fn(Environment, HandleText) -> bool` is the safe detached
//!   bridge for synchronous provider-unregistration handlers that prune
//!   `MainThread.LanguageModels.EmbeddingProviders` through
//!   `MainThreadWriteSync!`: it spawns
//!   `Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment::Fn`
//!   on the current Tokio runtime handle after the prune and returns `true`
//!   when a task was spawned.
//! - The spawned refresh recomputes the remaining embedding-model id set and
//!   sends `ExtHostEmbeddings$acceptEmbeddingModels` only when that set differs
//!   from the last announced set, so the ext host fires
//!   `vscode.lm.onDidChangeEmbeddingModels` after a bare `unregisterProvider`
//!   prune exactly as it does after the dedicated `unregisterEmbeddingProvider`
//!   effect.
//! - When no Tokio runtime is current (`tokio::runtime::Handle::try_current()`
//!   returns `Err`), `Schedule::Fn` returns `false` without spawning and never
//!   panics; the synchronous prune itself still applies.
//! - Under `ReactorMainThread`, the spawned task first awaits an ordered
//!   `EmbeddingProviders.Remove(&HandleText)` through the same registry actor
//!   before refreshing, so the detached removal enqueued by
//!   `MainThreadWriteSync!` is applied before the refresh reads the snapshot.
//!
//! ## Limits
//!
//! - The bridge is fire-and-forget: it returns before the refresh runs and
//!   reports no delivery outcome. `RefreshEmbeddingModelSet::Fn` deduplicates
//!   by model-id set and `NotifyEmbeddingModelsChanged::Fn` logs a failed
//!   notification instead of propagating it.
//! - Outside a Tokio runtime no refresh is scheduled, so an embedding provider
//!   pruned there leaves the ext host's announced model set untouched until the
//!   next refresh on a runtime.
//! - The bridge refreshes only the embedding model set; it does not touch the
//!   chat model set or any other provider-family registry.

pub mod Schedule;

pub mod Should_Schedule;

#[cfg(test)]
mod Test;
