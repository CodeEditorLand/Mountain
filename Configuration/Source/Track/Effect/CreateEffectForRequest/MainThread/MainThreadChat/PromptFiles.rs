//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::PromptFiles: prompt-file provider helpers
//!
//! ## Contract
//!
//! - `NormalizePromptResource::Fn(&Value, &str, &Value) -> Value`: normalizes
//!   one prompt-file resource returned by the ext host into the `Chat.*` DTO
//!   shape, filling the fields the ext-host provider does not send (`source`,
//!   `extensionId`, `sessionTypes`, ...) with deterministic defaults.
//! - `PromptFileRegistry::Fn(&ChatState, &str) -> Option<&Registry>`: returns
//!   the `Chat.*` registry that stores one prompt-file type's resources.
//! - `PullPromptFileResources::Fn(&Arc<ApplicationRunTime>, &ChatState, &str,
//!   &str) -> bool`: pulls one prompt-file provider's resources through Cocoon
//!   `ExtHostChatProvider$providePromptFiles` (the ext host's
//!   `ExtHostChatAgents2.$providePromptFiles(handle, type, context, token)`)
//!   and merges them into the matching `Chat.*` registry (or the per-handle
//!   `PromptFiles["<handle>:resources"]` slot for `prompt` type); returns
//!   `true` when the pull succeeded.
//! - `EnsurePromptFileResources::Fn(&Arc<ApplicationRunTime>, &ChatState,
//!   &str)`: pulls every registered prompt-file provider of `Type` that has not
//!   been pulled yet (the registration-time pull failed or the ext host was not
//!   ready).
//! - `NotifyPromptFileChange::Fn(&str)`: sends the ext-host change notification
//!   for one prompt-file type so the `ExtHostChatAgents2` cached `provide*`
//!   promise is cleared and the extension-facing `onDidChange*` event fires.
//!
//! ## Limits
//!
//! - Prompt-file pulls time out after 15 s and a failed pull leaves the
//!   provider unpulled so a later getter retries; the provider change
//!   notification is fire-and-forget.
//! - The helpers hold no state; providers and resources live in
//!   `ApplicationState.Feature.MainThread.Chat`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Prompt-file resource normalizer.
#[path = "PromptFiles/NormalizePromptResource.rs"]
pub mod NormalizePromptResource;

/// Prompt-file type to `Chat.*` registry lookup.
#[path = "PromptFiles/PromptFileRegistry.rs"]
pub mod PromptFileRegistry;

/// Prompt-file provider resource pull.
#[path = "PromptFiles/PullPromptFileResources.rs"]
pub mod PullPromptFileResources;

/// Unpulled prompt-file provider sweep.
#[path = "PromptFiles/EnsurePromptFileResources.rs"]
pub mod EnsurePromptFileResources;

/// Ext-host prompt-file change notification.
#[path = "PromptFiles/NotifyPromptFileChange.rs"]
pub mod NotifyPromptFileChange;
