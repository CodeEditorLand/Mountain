//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels: chat model registry and access helpers
//!
//! ## Contract
//!
//! - `NotifyChatModelsChanged::Fn()`: sends
//!   `ExtHostChatProvider$onChatModelsChange`.
//! - `CollectChatModelIDs::Fn(&Arc<ApplicationRunTime>) -> Vec<String>`: pulls
//!   every registered vendor's chat model identifiers through
//!   `ExtHostChatProvider$provideLanguageModelChatInfo`.
//! - `RefreshChatModelSet::Fn(&Arc<ApplicationRunTime>)`: recomputes the
//!   model-id set and notifies only when it changed.
//! - `HasAuthSession::Fn(&Arc<ApplicationRunTime>, &str) -> bool`: whether an
//!   internal authentication session is stored for a provider extension.
//! - `IdentifierRecord::Fn(&str) -> Value`: serializes one extension identifier
//!   as `{ value, _lower }`.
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
#[path = "ChatModels/NotifyChatModelsChanged.rs"]
pub mod NotifyChatModelsChanged;

/// Chat model identifier collection.
#[path = "ChatModels/CollectChatModelIDs.rs"]
pub mod CollectChatModelIDs;

/// Chat model-set refresh.
#[path = "ChatModels/RefreshChatModelSet.rs"]
pub mod RefreshChatModelSet;

/// Internal auth-session check.
#[path = "ChatModels/HasAuthSession.rs"]
pub mod HasAuthSession;

/// Extension identifier record.
#[path = "ChatModels/IdentifierRecord.rs"]
pub mod IdentifierRecord;

/// Model access-list notification.
#[path = "ChatModels/NotifyModelAccessChanged.rs"]
pub mod NotifyModelAccessChanged;
