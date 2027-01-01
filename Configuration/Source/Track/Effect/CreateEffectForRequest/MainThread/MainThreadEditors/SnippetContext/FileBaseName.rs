//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::FileBaseName: file name without extension

impl MainThreadEditorsSnippetContext {

	/// The file name without its final extension.
	pub(crate) fn FileBaseName(&self) -> String {
		let Name = self.FileName();

		match Name.rfind('.') {
			Some(Dot) if Dot > 0 => Name[..Dot].to_string(),

			_ => Name,
		}
	}
}

use super::MainThreadEditorsSnippetContext;
