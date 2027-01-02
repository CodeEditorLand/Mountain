//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::DisposeCustomEditorDocumentsForViewType: removes every document registered for `ViewType` and returns them

/// Removes every document registered for `ViewType` and returns them.
pub fn Fn(ViewType: &str) -> Vec<CustomEditorDocumentState> {
	WithDocuments(|Documents| -> Vec<CustomEditorDocumentState> {
		let Entries: Vec<(String, CustomEditorDocumentState)> =
			Documents.range_cloned::<String, _>(..).collect();

		let mut Removed = Vec::new();

		for (Key, mut State) in Entries {
			if State.ViewType != ViewType {
				continue;
			}

			State.Phase = CustomEditorPhase::Disposed;

			State.WebviewLive = false;

			State.Dirty = false;

			let _ = Documents.remove(&Key);

			Removed.push(State);
		}

		Removed
	})
}

use std::sync::{Arc, Mutex, OnceLock};

use Common::{
	CustomEditor,
	CustomEditor::ContractCustomEditor as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use url::Url;

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	State::WithDocuments::Fn as WithDocuments,
	Types::{
		CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
		CustomEditorPhase::TypesCustomEditorPhase as CustomEditorPhase,
	},
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
