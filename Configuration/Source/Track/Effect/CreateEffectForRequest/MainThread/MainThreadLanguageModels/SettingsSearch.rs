//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch: AI settings-search fan-out and cancellation
//!
//! ## Contract
//!
//! - `StartAiSettingsSearch::Fn(&Arc<ApplicationRunTime>, String, Value,
//!   Option<String>) -> Vec<Value>`: fans one search out to every registered
//!   settings-search provider and returns the started handles.
//! - `ReverseRequestCancellable::Fn(&Arc<ApplicationRunTime>, &str, Value,
//!   u64, watch::Receiver<bool>) -> Result<Value, String>`: sends one reverse
//!   request that can be aborted by the cancel signal.
//! - `Cancellation`: process-wide cancellation markers and per-search watch
//!   signals.
//!
//! ## Limits
//!
//! - The helpers hold no state; providers and results live in
//!   `ApplicationState.Feature.MainThread.LanguageModels`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// AI settings-search fan-out.
#[path = "SettingsSearch/StartAiSettingsSearch.rs"]
pub mod StartAiSettingsSearch;

/// Cancellable reverse request.
#[path = "SettingsSearch/ReverseRequestCancellable.rs"]
pub mod ReverseRequestCancellable;

/// Process-wide cancellation state.
#[path = "SettingsSearch/Cancellation.rs"]
pub mod Cancellation;
