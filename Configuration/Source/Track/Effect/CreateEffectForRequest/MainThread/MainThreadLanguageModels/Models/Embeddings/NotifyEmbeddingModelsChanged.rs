//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Embeddings::NotifyEmbeddingModelsChanged: embedding model-set notification

/// Sends `ExtHostEmbeddings$acceptEmbeddingModels(models)` to the extension
/// host, which replaces its known model set and fires
/// `vscode.lm.onDidChangeEmbeddingModels`.
pub(in super::super::super) async fn Fn(Models:Vec<String>) {
	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostEmbeddings$acceptEmbeddingModels".to_string(),
		json!([Models]),
	)
	.await;
}

use serde_json::json;
