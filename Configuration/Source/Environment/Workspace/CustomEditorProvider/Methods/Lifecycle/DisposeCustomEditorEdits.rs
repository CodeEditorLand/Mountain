//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::DisposeCustomEditorEdits: leaf

impl MountainEnvironment {
/// Disposes specific edit ids through `$disposeEdits`.
	pub async fn DisposeCustomEditorEdits(
		&self,

		ViewType:String,

		ResourceURI:Url,

		EditIDs:Vec<u32>,
	) -> Result<(), Error_Common::Enum> {
		if ViewType.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ViewType".to_string(),
				Reason:"ViewType cannot be empty".to_string(),
			});
		}

		if ResourceURI.as_str().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ResourceURI".to_string(),
				Reason:"ResourceURI cannot be empty".to_string(),
			});
		}

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		IPCProvider
			.SendNotificationToSideCar(
				Sidecar,
				format!(
					"{}$disposeEdits",
					Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
				),
				json!([
					json!({ "external": Resource }),
					ViewType.clone(),
					EditIDs
				]),
			)
			.await?;

		let Key = CustomEditorDocumentKey(&ViewType, &Resource);

		WithDocuments(|Documents| {
			if let Some(mut State) = Documents.get_cloned(&Key) {
				State.Edits.retain(|Edit| !EditIDs.contains(&Edit.EditID));

				State.CurrentEditIndex = State.Edits.len() as i64 - 1;

				let _ = Documents.insert(Key, State);
			}
		});

		Ok(())
	}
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
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::super::super::State::LookupSidecarForViewType::Fn as LookupSidecarForViewType;
use super::super::super::super::State::WithDocuments::Fn as WithDocuments;
use super::super::super::super::Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey;
