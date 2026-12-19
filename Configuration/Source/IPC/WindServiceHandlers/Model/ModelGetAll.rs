//! # Mountain::IPC::WindServiceHandlers::Model::ModelGetAll
//!
//! ## What this is
//!
//! Bulk snapshot of every open text model (`uri`, `content`, `version`,
//! `languageId`); used by Wind on workbench restore to repopulate the Monaco
//! model registry without per-tab `ModelOpen` round-trips.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure read of shared state.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let All = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Documents
		.GetAll()
		.into_iter()
		.map(|(URI, Document)| {
			json!({
				"content": Document.Lines.join(&Document.EOL),
				"languageId": Document.LanguageIdentifier,
				"uri": URI,
				"version": Document.Version,
			})
		})
		.collect::<Vec<_>>();

	Ok(Value::Array(All))
}
