//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorOutline: leaf

/// Records the ext-host outline snapshot for the document owning `Handle`.
pub fn Fn(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	Handle:&str,

	Version:i64,

	Symbols:Value,

	Active:i64,
) -> Option<CustomEditorDocumentState> {
	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let Entries:Vec<(String, CustomEditorDocumentState)> =
				Documents.range_cloned::<String, _>(..).collect();

			for (Key, mut State) in Entries {
				if State.Handle.as_deref() != Some(Handle) {
					continue;
				}

				State.Outline = Some(json!({
					"active": Active,
					"symbols": Symbols,
					"version": Version,
				}));

				let _ = Documents.insert(Key, State.clone());

				return Some(State);
			}

			None
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"edits": [],
			"outline": State.Outline,
			"phase": State.Phase.AsStr(),
			"uri": State.Resource,
			"viewType": State.ViewType,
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
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
use super::super::State::WithDocuments::Fn as WithDocuments;
use super::super::Operations::EmitSky::Fn as EmitSky;
