//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::ReadNotebookBytes: file notebook reader

/// Reads the bytes behind a `file:` notebook URI through the file service.
pub(in super::super) async fn Fn(
	run_time: &Arc<ApplicationRunTime>,

	URI: &str,

	Components: &Value,
) -> Option<Vec<u8>> {
	let Scheme = Components.get("scheme").and_then(Value::as_str).unwrap_or("");

	if !(URI.starts_with("file://")
		|| Scheme == "file"
		|| (Components.is_string() && URI.starts_with('/')))
	{
		dev_log!(
			"ipc",
			"warn: [Notebooks] hydration skipped for non-file notebook URI \
			 '{}' (scheme '{}'): only file: notebooks are hydrated",
			URI,
			Scheme
		);

		return None;
	}

	let URI_Text = if URI.starts_with("file://") {
		URI.to_string()
	} else if URI.starts_with('/') {
		Hosted::URL::File::Fn(URI)
	} else {
		format!("file:///{}", URI)
	};

	let Path:PathBuf =
		crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Shape::StripFileURI::Fn(
			&URI_Text,
		);

	let FSReader: Arc<dyn Reader::ContractReader> =
		run_time.Environment.Require();

	FSReader.ReadFile(&Path).await.ok()
}

use std::{path::PathBuf, sync::Arc};

use serde_json::Value;
use Common::{
	Environment::Requires::EnvironmentRequires as _,
	FileSystem::Reader,
};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
