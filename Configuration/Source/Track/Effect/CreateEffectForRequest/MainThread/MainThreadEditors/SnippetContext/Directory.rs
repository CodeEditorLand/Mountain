//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::Directory: directory portion of the path

impl MainThreadEditorsSnippetContext {

	/// The directory portion of the path.
	pub(crate) fn Directory(&self) -> String {
		let Path = self.Path();

		match Path.rfind('/') {
			Some(Slash) => Path[..Slash].to_string(),

			None => String::new(),
		}
	}
}

use super::MainThreadEditorsSnippetContext;
