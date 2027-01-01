//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::FromURI: snippet context constructor

impl MainThreadEditorsSnippetContext {
	/// Derives the file parts from an editor URI string.
	pub(crate) fn FromURI(URI: &str) -> Self { Self { URI: URI.to_string() } }
}

use super::MainThreadEditorsSnippetContext;
