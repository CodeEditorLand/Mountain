//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models: chat-model, embedding-model and tool helpers
//!
//! ## Contract
//!
//! - `ChatModels`: chat model identifier collection, model-list refresh and
//!   model access-list notification helpers.
//! - `Embeddings`: embedding model identifier collection, model-set refresh and
//!   model-set notification helpers.
//! - `Tools`: ext-host tool DTO construction and tool DTO change notification.
//!
//! ## Limits
//!
//! - The helpers hold no state; providers, tools, models and selections live
//!   in `ApplicationState.Feature.MainThread.LanguageModels`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Chat model registry and access helpers.
#[path = "Models/ChatModels.rs"]
pub mod ChatModels;

/// Embedding model registry helpers.
#[path = "Models/Embeddings.rs"]
pub mod Embeddings;

/// Language-model tool helpers.
#[path = "Models/Tools.rs"]
pub mod Tools;
