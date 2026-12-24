//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::Resources: chat resource registry helpers
//!
//! ## Contract
//!
//! - `ResourceKey::Fn(&Value) -> Option<String>`: returns the registry key for
//!   one provided chat resource (URI first, then name, then id); `None` when
//!   the value is not a resource record.
//! - `ProvideResources::Fn(&Registry, &Value) -> Value`: merges any resource
//!   array carried by a `provide*` payload into `Registry` and returns the
//!   registry's current values.
//!
//! ## Limits
//!
//! - The helpers hold no state; the `Chat.*` registries live in
//!   `ApplicationState.Feature.MainThread.Chat`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Provided-resource registry key reader.
#[path = "Resources/ResourceKey.rs"]
pub mod ResourceKey;

/// `provide*` payload merge and registry snapshot.
#[path = "Resources/ProvideResources.rs"]
pub mod ProvideResources;
