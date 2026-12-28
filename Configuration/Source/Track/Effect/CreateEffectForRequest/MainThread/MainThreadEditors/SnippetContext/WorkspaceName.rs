//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::WorkspaceName: last directory segment

impl Struct {

	/// The last segment of the directory path.
	pub(crate) fn WorkspaceName(&self) -> String {
		self.Directory().rsplit('/').next().unwrap_or("").to_string()
	}
}

use super::Struct;
