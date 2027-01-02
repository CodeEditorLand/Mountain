//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Contract::ImplCustomEditor: registers a custom editor provider for `ViewType`

#[async_trait]
impl CustomEditor::ContractCustomEditor for MountainEnvironment {
	/// Registers a custom editor provider for `ViewType`.
	async fn RegisterCustomEditorProvider(
		&self,

		ViewType: String,

		_Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",
			"[CustomEditorProvider] Registering provider for view type: {}",
			ViewType
		);

		// Validate ViewType is non-empty
		if ViewType.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ViewType".to_string(),
				Reason: "ViewType cannot be empty".to_string(),
			});
		}

		// Store ViewType -> SidecarID; the options payload may carry
		// `sidecarId`, otherwise `cocoon-main` is the default extension host.
		let ProviderOptions = _Options.clone();

		let SidecarID = M!(_Options |> Key("sidecarId") |> Texted |> Or("cocoon-main") |> Genic);

		let IsNew = !GetRegistry().contains_key(&ViewType);

		let _ = GetRegistry().insert(ViewType.clone(), SidecarID.clone());

		NoteCustomEditorProviderRegistered(&ViewType, ProviderOptions);

		dev_log!(
			"extensions",
			"[CustomEditorProvider] {} provider registered: viewType={} \
			 sidecar={}",
			if IsNew { "New" } else { "Updated" },
			ViewType,
			SidecarID
		);

		Ok(())
	}

	/// Removes the custom editor provider for `ViewType`.
	async fn UnregisterCustomEditorProvider(
		&self,

		ViewType: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",
			"[CustomEditorProvider] Unregistering provider for view type: {}",
			ViewType
		);

		let Removed = GetRegistry().remove(&ViewType).is_some();

		NoteCustomEditorProviderUnregistered(&ViewType);

		for State in DisposeCustomEditorDocumentsForViewType(&ViewType) {
			if let Some(Handle) = &State.Handle {
				EmitSky(
					&self.ApplicationHandle,
					"sky://webview/dispose",
					json!({ "handle": Handle }),
				);
			}

			#[cfg(not(feature = "ReactorDiagnostics"))]
			self.RemoveCustomEditorDocumentMirror(
				&State.ViewType,
				&State.Resource,
			);

			#[cfg(feature = "ReactorDiagnostics")]
			self.RemoveCustomEditorDocumentMirror(
				&State.ViewType,
				&State.Resource,
			)
			.await;
		}

		dev_log!(
			"extensions",
			"[CustomEditorProvider] Provider unregistered: viewType={} \
			 (was_present={})",
			ViewType,
			Removed
		);

		Ok(())
	}

	/// Proxies a custom document save to Cocoon and emits the saved event.
	async fn OnSaveCustomDocument(
		&self,

		ViewType: String,

		ResourceURI: Url,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",
			"[CustomEditorProvider] OnSaveCustomDocument called for '{}' at \
			 '{}'",
			ViewType,
			ResourceURI
		);

		// Workbench → extension save reverse-RPC. The vanilla
		// `ExtHostCustomEditors$onSave` route (with Mountain's legacy
		// `ExtHostCustomEditors$onSaveCustomDocument` alias) fans out to the
		// provider's `saveCustomDocument(document, cancellationToken)` inside
		// Cocoon. Mountain records the `Saved` state and emits
		// `sky://customEditor/saved` from `SaveCustomEditorDocument`.
		match self
			.SaveCustomEditorDocument(ViewType.clone(), ResourceURI.clone())
			.await
		{
			Ok(_) => {
				dev_log!(
					"extensions",
					"[CustomEditorProvider] OnSaveCustomDocument completed \
					 for '{}' at '{}'",
					ViewType,
					ResourceURI
				);

				Ok(())
			},

			Err(Error) => {
				dev_log!(
					"extensions",
					"warn: [CustomEditorProvider] OnSaveCustomDocument failed \
					 for '{}' at '{}': {:?}",
					ViewType,
					ResourceURI,
					Error
				);

				Err(Error)
			},
		}
	}

	/// Asks the provider's sidecar to resolve a custom editor into
	/// `WebviewPanelHandle`.
	async fn ResolveCustomEditor(
		&self,

		ViewType: String,

		ResourceURI: Url,

		WebviewPanelHandle: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",
			"[CustomEditorProvider] Resolving custom editor for '{}' on \
			 resource '{}'",
			ViewType,
			ResourceURI
		);

		// Resolve with the vanilla argument order and route to the sidecar
		// registered for this view type.
		self.ResolveCustomEditorDetailed(
			ViewType,
			ResourceURI,
			WebviewPanelHandle,
			json!({
				"active": false,
				"contentOptions": {},
				"options": {},
				"title": "",
			}),
			0,
		)
		.await
	}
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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Operations::{
		DisposeCustomEditorDocumentsForViewType::Fn as DisposeCustomEditorDocumentsForViewType,
		EmitSky::Fn as EmitSky,
	},
	Registry::{
		NoteCustomEditorProviderRegistered::Fn as NoteCustomEditorProviderRegistered,
		NoteCustomEditorProviderUnregistered::Fn as NoteCustomEditorProviderUnregistered,
	},
	State::GetRegistry::Fn as GetRegistry,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
