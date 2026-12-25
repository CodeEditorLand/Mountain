//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Embeddings: embedding model registry helpers
//!
//! ## Contract
//!
//! - `CollectEmbeddingModelIDs::Fn(&LanguageModelState) -> Vec<String>`:
//!   collects the registered embedding model identifiers.
//! - `NotifyEmbeddingModelsChanged::Fn(Vec<String>)`: sends
//!   `ExtHostEmbeddings$acceptEmbeddingModels(models)`.
//! - `RefreshEmbeddingModelSet::Fn(&Arc<ApplicationRunTime>)`: recomputes the
//!   embedding model-id set and notifies only when it changed.
//!
//! ## Limits
//!
//! - The helpers hold no state; providers and selections live in
//!   `ApplicationState.Feature.MainThread.LanguageModels`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Embedding model identifier collection.
#[path = "Embeddings/CollectEmbeddingModelIDs.rs"]
pub mod CollectEmbeddingModelIDs;

/// Embedding model-set notification.
#[path = "Embeddings/NotifyEmbeddingModelsChanged.rs"]
pub mod NotifyEmbeddingModelsChanged;

/// Embedding model-set refresh.
#[path = "Embeddings/RefreshEmbeddingModelSet.rs"]
pub mod RefreshEmbeddingModelSet;
