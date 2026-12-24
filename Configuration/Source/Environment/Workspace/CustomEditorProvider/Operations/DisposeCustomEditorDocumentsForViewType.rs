//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::DisposeCustomEditorDocumentsForViewType: leaf

/// Removes every document registered for `ViewType` and returns them.
pub fn Fn(
	ViewType:&str,
) -> Vec<CustomEditorDocumentState> {
	WithDocuments(|Documents| -> Vec<CustomEditorDocumentState> {
		let Entries:Vec<(String, CustomEditorDocumentState)> =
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
use bbtree::BBTreeMap;
use Common::{
	CustomEditor,
	CustomEditor::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use url::Url;
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::super::Types::CustomEditorPhase::Enum as CustomEditorPhase;
use super::super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
use super::super::super::State::WithDocuments::Fn as WithDocuments;
