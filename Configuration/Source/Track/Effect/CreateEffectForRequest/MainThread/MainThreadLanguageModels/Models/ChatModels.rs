//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels: chat model registry and access helpers
//!
//! ## Contract
//!
//! - `NotifyChatModelsChanged::Fn()`: sends
//!   `ExtHostChatProvider$onChatModelsChange`.
//! - `CollectChatModelIds::Fn(&Arc<ApplicationRunTime>) -> Vec<String>`:
//!   pulls every registered vendor's chat model identifiers through
//!   `ExtHostChatProvider$provideLanguageModelChatInfo`.
//! - `RefreshChatModelSet::Fn(&Arc<ApplicationRunTime>)`: recomputes the
//!   model-id set and notifies only when it changed.
//! - `HasAuthSession::Fn(&Arc<ApplicationRunTime>, &str) -> bool`: whether an
//!   internal authentication session is stored for a provider extension.
//! - `IdentifierRecord::Fn(&str) -> Value`: serializes one extension
//!   identifier as `{ value, _lower }`.
//! - `NotifyModelAccessChanged::Fn(Vec<Value>)`: sends
//!   `ExtHostChatProvider$updateModelAccesslist`.
//!
//! ## Limits
//!
//! - The helpers hold no state; providers and selections live in
//!   `ApplicationState.Feature.MainThread.LanguageModels`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Chat model-list change notification.
pub mod NotifyChatModelsChanged;

/// Chat model identifier collection.
pub mod CollectChatModelIds;

/// Chat model-set refresh.
pub mod RefreshChatModelSet;

/// Internal auth-session check.
pub mod HasAuthSession;

/// Extension identifier record.
pub mod IdentifierRecord;

/// Model access-list notification.
pub mod NotifyModelAccessChanged;
