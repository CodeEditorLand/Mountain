//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools: language-model tool helpers
//!
//! ## Contract
//!
//! - `ToolDTOOf::Fn(&Value) -> Option<Value>`: builds one ext-host `$getTools`
//!   / `$onDidChangeTools` DTO from a stored tool registration.
//! - `ToolDTOs::Fn(&LanguageModelState) -> Vec<Value>`: builds the sorted tool
//!   DTO list for the current registry.
//! - `NotifyToolsChanged::Fn(Vec<Value>)`: sends
//!   `ExtHostLanguageModelTools$onDidChangeTools`.
//!
//! ## Limits
//!
//! - The helpers hold no state; tools live in
//!   `ApplicationState.Feature.MainThread.LanguageModels`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Ext-host tool DTO builder.
#[path = "Tools/ToolDTOOf.rs"]
pub mod ToolDTOOf;

/// Sorted tool DTO list.
#[path = "Tools/ToolDTOS.rs"]
pub mod ToolDTOs;

/// Tool DTO change notification.
#[path = "Tools/NotifyToolsChanged.rs"]
pub mod NotifyToolsChanged;
