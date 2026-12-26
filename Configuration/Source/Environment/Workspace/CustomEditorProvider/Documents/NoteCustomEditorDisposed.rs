//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorDisposed: leaf

/// Removes one document state and emits the webview disposal event.
pub fn Fn(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,
) -> Option<CustomEditorDocumentState> {

	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let mut State = WithDocuments(|Documents| Documents.remove(&Key))?;

	State.Phase = CustomEditorPhase::Disposed;

	State.WebviewLive = false;

	State.Dirty = false;

	if let Some(Handle) = &State.Handle {
		EmitSky(
			ApplicationHandle,

			"sky://webview/dispose",

			json!({ "handle": Handle }),
		);
	}

	EmitSky(
		ApplicationHandle,

		"sky://editor/apply-text-edits",

		json!({
			"dirty": false,
			"disposed": true,
			"edits": [],
			"phase": State.Phase.AsStr(),
			"uri": Resource,
			"viewType": ViewType,
		}),
	);

	Some(State)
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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Operations::{
		CustomEditorDocumentKey::Fn as CustomEditorDocumentKey,
		EmitSky::Fn as EmitSky,
	},
	State::WithDocuments::Fn as WithDocuments,
	Types::{
		CustomEditorDocumentState::Struct as CustomEditorDocumentState,
		CustomEditorPhase::Enum as CustomEditorPhase,
	},
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
