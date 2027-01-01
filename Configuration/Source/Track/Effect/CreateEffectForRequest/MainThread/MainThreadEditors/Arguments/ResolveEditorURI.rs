//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Arguments::ResolveEditorURI: editor id to URI resolver

/// Resolves an editor id to a URI through the notebook and text editor
/// registries, falling back to the id itself when it already looks like a URI.
pub fn Fn(RunTime:&ApplicationRunTime, ID:&str) -> String {

	if ID.is_empty() {
		return String::new();
	}

	let Feature = &RunTime.Environment.ApplicationState.Feature;

	for Registry in [
		&Feature.MainThread.Notebooks.Editors,

		&Feature.MainThread.Editors.TextEditors,
	] {
		if let Some(Editor) = Registry.Get(ID) {
			if let Some(URI) = Editor.get("uri") {
				let Text = super::KeyText::Fn(URI);

				if !Text.is_empty() {
					return Text;
				}
			}
		}
	}

	if ID.contains("://") || ID.starts_with('/') || ID.starts_with("untitled:")

	{
		return ID.to_string();
	}

	if ID.len() > 2 {
		let Bytes = ID.as_bytes();

		if Bytes[1] == b':' && (Bytes[0] as char).is_ascii_alphabetic() {
			return ID.to_string();
		}
	}

	String::new()
}

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
