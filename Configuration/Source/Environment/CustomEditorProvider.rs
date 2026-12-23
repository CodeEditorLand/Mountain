//! # LibraryMountain::Environment::CustomEditorProvider: custom editor provider and document state
//!
//! ## Contract
//!
//! - `CustomEditor::Trait` for `MountainEnvironment`: maintains a
//!   process-global `ViewType -> SidecarID` provider registry and a `ViewType
//!   -> Options` provider-options registry; `RegisterCustomEditorProvider`
//!   validates a non-empty `ViewType`, reads `sidecarId` from options (default
//!   `cocoon-main`) and records `ProviderRegistered`;
//!   `UnregisterCustomEditorProvider` removes the entry and disposes every
//!   document registered for the view type.
//! - One `CustomEditorDocumentState` per `(ViewType, Resource)` is kept in a
//!   process-global registry and mirrored into
//!   `ApplicationState.Feature.Markers.ActiveCustomDocuments` as a
//!   `CustomDocumentStateDTO`. The state machine is
//!   `ProviderRegistered(ViewType)` -> `ResourceOpened` -> `Resolved(Handle,
//!   InitData, Position)` -> `Edited` -> `Saved` ->
//!   `Reverted`/`Undone`/`Redone` -> `Disposed`.
//! - `NoteCustomEditorEdit`, `NoteCustomEditorContentChange`,
//!   `NoteCustomEditorOutline` and `NoteCustomEditorSelection` (called by
//!   `MainThreadServices` for the ext-host `$onDidEdit`, `$onContentChange`,
//!   `$onDidChangeCustomEditorOutline` and
//!   `$onDidChangeCustomTextEditorSelection` relays) update the state, mark
//!   edits dirty, record edit ids/labels and the outline/selection snapshot,
//!   and emit Sky document/UI updates: `sky://editor/apply-text-edits` for
//!   edits/content changes/reverts/undo/redo/outline and
//!   `sky://customEditor/saved` for saves. Disposal emits
//!   `sky://webview/dispose` for a live handle and removes the mirrored DTO.
//! - `ResolveCustomEditor` / `ResolveCustomEditorDetailed` require a registered
//!   provider and a non-empty handle, route to the registered sidecar, and mark
//!   the document `Resolved` with a live webview panel; `OnSaveCustomDocument`
//!   proxies `ExtHostCustomEditors$onSave` (30 s), marks the document `Saved`
//!   and emits `sky://customEditor/saved`.
//! - `CreateCustomEditorDocument`, `SaveCustomEditorDocumentAs`,
//!   `UndoCustomEditor`, `RedoCustomEditor`, `RevertCustomEditor`,
//!   `ResolveCustomEditorOutline`, `ResolveCustomEditorInlineDiff`,
//!   `ResolveCustomEditorSideBySideDiff`, `DisposeCustomEditorDocument` and
//!   `DisposeCustomEditorEdits` send the matching vanilla
//!   `ExtHostCustomEditors$*` reverse requests/notifications and update the
//!   state machine.
//! - `LookupSidecarForViewType(<ViewType>) -> String`: returns the registered
//!   sidecar or `cocoon-main`.
//! - `LookupSidecarForHandle(<Handle>) -> String`: returns the sidecar of the
//!   live document bound to `<Handle>`, or `cocoon-main` when none matches.
//! - Refuses empty `ViewType`/handle/URI (mechanism: `Result` returning
//!   `InvalidArgument`), an unregistered provider (mechanism: `Result`
//!   returning `FeatureNotAvailable`), and save proxy failures become
//!   `IPCError` with the sidecar error text.
//!
//! ## Limits
//!
//! - The document state registry is process-global and not persisted; it is
//!   rebuilt as documents are reopened. Custom-document backups
//!   (`CustomDocumentBackup`/`backupId`) and hot-exit state are not persisted:
//!   the ext-host `$onDidEdit`/`$onContentChange` relays carry no document
//!   text, so there is nothing durable to write, and Sky's custom-editor model
//!   reports `canHotExit: false` (`InstallWebView` Limits).
//! - `sky://editor/apply-text-edits` updates carry no text content because the
//!   ext-host `$onDidEdit`/`$onContentChange` relays carry none; the emitted
//!   `edits` array is empty and Sky's text-edit handler ignores it. The dirty
//!   flag, edit id/label, outline, selection and phase are carried in the event
//!   payload for Sky observers: `InstallWebView`'s custom-editor working-copy
//!   model consumes `phase`/`editId`/`label`/`dirty` (pushing undo/redo
//!   elements and updating the workbench dirty indicator), while the webview
//!   content itself is updated by the extension through the existing webview
//!   message/HTML channels.
//! - Outline and selection snapshots are stored in Mountain state and emitted
//!   on `sky://editor/apply-text-edits`; there is no dedicated Sky outline UI.
//! - Reverse requests resolve the owning sidecar through
//!   `LookupSidecarForViewType` when the method receives a `ViewType`, and
//!   through `LookupSidecarForHandle` for handle-only navigation methods; both
//!   fall back to `cocoon-main` when the view type/handle is unknown.
//! - `ResolveCustomEditorOutline`, `ResolveCustomEditorInlineDiff`,
//!   `ResolveCustomEditorSideBySideDiff`, `ResolveCustomTextEditorNavigation`,
//!   `DisposeCustomTextEditorNavigation`, `RevealCustomTextEditorRange`,
//!   `CaptureCustomTextEditorViewState`, `RestoreCustomTextEditorViewState`,
//!   `ReleaseCustomTextEditorViewState` and `RevealCustomEditorOutlineSymbol`
//!   are exposed helpers with no Sky/workbench caller yet (the workbench
//!   custom-editor navigation surface is a proposed API): Mountain can send the
//!   outline/inline-diff/side-by-side-diff/navigation/reveal requests to the
//!   ext host, but no Sky UI flow consumes the returned outline, diff or
//!   navigation controller or paints the navigation state. The custom-editor
//!   outline and selection snapshots are still mirrored on
//!   `sky://editor/apply-text-edits`.
//!
//! Cohesive mechanism: the provider registries, the document state registry,
//! `NoteCustomEditor*`, the reverse helpers and the `CustomEditor::Trait` impl
//! share one process-wide view-type/document model.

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

use super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::CustomDocumentStateDTO::CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Process-global custom editor registry: ViewType → SidecarID.
/// Populated by `RegisterCustomEditorProvider`, consumed by
/// `ResolveCustomEditor` to route the save/resolve RPC to the
/// correct extension host sidecar.
static CustomEditorRegistry:OnceLock<BBTreeMap<String, String>> =
	OnceLock::new();

/// Returns the process-wide custom editor registry, initializing it on first
/// use.
fn GetRegistry() -> &'static BBTreeMap<String, String> {
	CustomEditorRegistry.get_or_init(BBTreeMap::new)
}

/// Return the sidecar identifier for a registered ViewType, or
/// `"cocoon-main"` as the canonical fallback.
pub fn LookupSidecarForViewType(ViewType:&str) -> String {
	GetRegistry()
		.get_cloned(ViewType)
		.unwrap_or_else(|| "cocoon-main".to_string())
}

/// Return the sidecar of the live custom-editor document bound to `Handle`,
/// or `"cocoon-main"` when no document currently holds that handle.
pub fn LookupSidecarForHandle(Handle:&str) -> String {
	WithDocuments(|Documents| {
		Documents.range_cloned::<String, _>(..).find_map(|(_, State)| {
			(State.Handle.as_deref() == Some(Handle))
				.then(|| State.Sidecar.clone())
		})
	})
	.unwrap_or_else(|| "cocoon-main".to_string())
}

/// Sends one `ExtHostCustomEditors$<method_suffix>` request to `Sidecar` and
/// returns the reply, mirroring `ProxyCocoon`'s method/error handling.
async fn ProxyCustomEditor(
	run_time:&Arc<ApplicationRunTime>,

	Sidecar:&str,

	method_suffix:&str,

	params:Value,

	timeout_ms:u64,
) -> Result<Value, String> {
	let ipc:Arc<dyn IPC::Provider::Trait> = run_time.Environment.Require();

	let method = format!(
		"{}${}",
		Target::Enum::ExtHostCustomEditors.GetTargetPrefix(),
		method_suffix
	);

	M!(ipc.SendRequestToSideCar(
		Sidecar.to_string(),

		method,

		params,

		timeout_ms,
	)
	.await
	|> Text)
}

/// Lifecycle phase of one custom editor document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomEditorPhase {
	/// A provider is registered and a document was opened for it.
	ResourceOpened,

	/// The webview panel handle and init data were resolved.
	Resolved,

	/// The extension reported an edit or content change.
	Edited,

	/// The document was saved (or saved as) through the provider.
	Saved,

	/// The document was reverted through the provider.
	Reverted,

	/// An edit was undone.
	Undone,

	/// An edit was redone.
	Redone,

	/// The document or its provider was disposed.
	Disposed,
}

impl CustomEditorPhase {
	/// Returns the wire name used in Sky event payloads and state snapshots.
	pub fn AsStr(&self) -> &'static str {
		match self {
			Self::ResourceOpened => "ResourceOpened",

			Self::Resolved => "Resolved",

			Self::Edited => "Edited",

			Self::Saved => "Saved",

			Self::Reverted => "Reverted",

			Self::Undone => "Undone",

			Self::Redone => "Redone",

			Self::Disposed => "Disposed",
		}
	}
}

/// Validates the common custom-editor reverse-call arguments.
fn ValidateCustomEditorCall(
	ViewType:&str,

	ResourceURI:&Url,

	Handle:Option<&str>,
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

	if let Some(Handle) = Handle {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}
	}

	if !IsCustomEditorProviderRegistered(ViewType) {
		return Err(Error_Common::Enum::FeatureNotAvailable {
			FeatureName:format!("customEditor:{}", ViewType),
		});
	}

	Ok(())
}

impl MountainEnvironment {
	/// Returns the current runtime handle for proxy calls.
	fn CustomEditorRunTime(&self) -> Arc<ApplicationRunTime> {
		self.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone()
	}

	/// Mirrors one document state into `ApplicationState`.
	fn MirrorCustomEditorDocument(&self, State:&CustomEditorDocumentState) {
		if let Some(DTO) = CustomDocumentDTOOf(State) {
			self.ApplicationState.Feature.Markers.AddOrUpdateCustomDocument(
				CustomEditorDocumentKey(&State.ViewType, &State.Resource),
				DTO,
			);
		}
	}

	/// Removes one mirrored document DTO.
	fn RemoveCustomEditorDocumentMirror(&self, ViewType:&str, Resource:&str) {
		self.ApplicationState
			.Feature
			.Markers
			.RemoveCustomDocument(&CustomEditorDocumentKey(ViewType, Resource));
	}

	/// Opens a custom document through the vanilla `$createCustomDocument`.
	pub async fn CreateCustomEditorDocument(
		&self,

		ViewType:String,

		ResourceURI:Url,

		BackupId:Option<String>,

		UntitledDocumentData:Option<Value>,
	) -> Result<Value, Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		let Result = ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"createCustomDocument",
			json!([
				json!({ "external": Resource }),
				ViewType.clone(),
				BackupId,
				UntitledDocumentData.unwrap_or(Value::Null),
				0
			]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		let Editable =
			Result.get("editable").and_then(Value::as_bool).unwrap_or(false);

		let State = NoteCustomEditorDocumentOpened(
			&ViewType, &Resource, &Sidecar, Editable,
		);

		self.MirrorCustomEditorDocument(&State);

		Ok(Result)
	}

	/// Resolves a custom editor with vanilla init data and position.
	pub async fn ResolveCustomEditorDetailed(
		&self,

		ViewType:String,

		ResourceURI:Url,

		WebviewPanelHandle:String,

		InitData:Value,

		Position:u32,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(
			&ViewType,
			&ResourceURI,
			Some(&WebviewPanelHandle),
		)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let Init = NormalizeCustomEditorInitData(InitData);

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		IPCProvider
			.SendNotificationToSideCar(
				Sidecar,
				format!(
					"{}$resolveCustomEditor",
					Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
				),
				json!([
					json!({ "external": Resource }),
					WebviewPanelHandle.clone(),
					ViewType.clone(),
					Init.clone(),
					Position
				]),
			)
			.await?;

		if let Some(State) = NoteCustomEditorResolved(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			&WebviewPanelHandle,
			Init,
			Position,
		) {
			self.MirrorCustomEditorDocument(&State);
		}

		Ok(())
	}

	/// Saves a custom document through the vanilla `$onSave`.
	pub async fn SaveCustomEditorDocument(
		&self,

		ViewType:String,

		ResourceURI:Url,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"onSave",
			json!([json!({ "external": Resource }), ViewType.clone(), 0]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorSaved(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			None,
		) {
			self.MirrorCustomEditorDocument(&State);
		}

		Ok(())
	}

	/// Saves a custom document to a new resource through `$onSaveAs`.
	pub async fn SaveCustomEditorDocumentAs(
		&self,

		ViewType:String,

		ResourceURI:Url,

		TargetURI:Url,
	) -> Result<Value, Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		if TargetURI.as_str().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"TargetURI".to_string(),
				Reason:"TargetURI cannot be empty".to_string(),
			});
		}

		let Resource = ResourceURI.to_string();

		let Target = TargetURI.to_string();

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let run_time = self.CustomEditorRunTime();

		let Result = ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"onSaveAs",
			json!([
				json!({ "external": Resource }),
				ViewType.clone(),
				json!({ "external": Target }),
				0
			]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorSaved(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			Some(&Target),
		) {
			self.RemoveCustomEditorDocumentMirror(&ViewType, &Resource);

			self.MirrorCustomEditorDocument(&State);
		}

		Ok(Result)
	}

	/// Sends `$undo` and records the resulting dirty state.
	pub async fn UndoCustomEditor(
		&self,

		ViewType:String,

		ResourceURI:Url,

		EditID:u32,

		IsDirty:bool,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"undo",
			json!([
				json!({ "external": Resource }),
				ViewType.clone(),
				EditID,
				IsDirty
			]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorUndone(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			EditID,
			IsDirty,
		) {
			self.MirrorCustomEditorDocument(&State);
		}

		Ok(())
	}

	/// Sends `$redo` and records the resulting dirty state.
	pub async fn RedoCustomEditor(
		&self,

		ViewType:String,

		ResourceURI:Url,

		EditID:u32,

		IsDirty:bool,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"redo",
			json!([
				json!({ "external": Resource }),
				ViewType.clone(),
				EditID,
				IsDirty
			]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorRedone(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			EditID,
			IsDirty,
		) {
			self.MirrorCustomEditorDocument(&State);
		}

		Ok(())
	}

	/// Sends `$revert` and resets the document state.
	pub async fn RevertCustomEditor(
		&self,

		ViewType:String,

		ResourceURI:Url,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"revert",
			json!([json!({ "external": Resource }), ViewType.clone(), 0]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorReverted(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
		) {
			self.MirrorCustomEditorDocument(&State);
		}

		Ok(())
	}

	/// Resolves a custom-editor outline through `$resolveCustomEditorOutline`.
	pub async fn ResolveCustomEditorOutline(
		&self,

		ViewType:String,

		ResourceURI:Url,

		Handle:String,
	) -> Result<Value, Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, Some(&Handle))?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"resolveCustomEditorOutline",
			json!([Handle, ViewType, json!({ "external": Resource }), 0]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Resolves a custom text editor's navigation controller through
	/// `$resolveCustomTextEditorNavigation`.
	pub async fn ResolveCustomTextEditorNavigation(
		&self,

		ViewType:String,

		ResourceURI:Url,

		Handle:String,
	) -> Result<Value, Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, Some(&Handle))?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"resolveCustomTextEditorNavigation",
			json!([Handle, ViewType, json!({ "external": Resource }), 0]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Disposes a custom text editor's navigation controller through
	/// `$disposeCustomTextEditorNavigation`.
	pub async fn DisposeCustomTextEditorNavigation(
		&self,

		Handle:String,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		IPCProvider
			.SendNotificationToSideCar(
				LookupSidecarForHandle(&Handle),
				format!(
					"{}$disposeCustomTextEditorNavigation",
					Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
				),
				json!([Handle]),
			)
			.await?;

		Ok(())
	}

	/// Reveals a range through `$revealCustomTextEditorRange`.
	pub async fn RevealCustomTextEditorRange(
		&self,

		Handle:String,

		Range:Value,

		Selection:Value,

		PreserveFocus:bool,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&LookupSidecarForHandle(&Handle),
			"revealCustomTextEditorRange",
			json!([Handle, Range, Selection, PreserveFocus, 0]),
			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Captures the navigation view state through
	/// `$captureCustomTextEditorViewState`.
	pub async fn CaptureCustomTextEditorViewState(
		&self,

		Handle:String,

		StateID:u32,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&LookupSidecarForHandle(&Handle),
			"captureCustomTextEditorViewState",
			json!([Handle, StateID]),
			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Restores the navigation view state through
	/// `$restoreCustomTextEditorViewState`.
	pub async fn RestoreCustomTextEditorViewState(
		&self,

		Handle:String,

		StateID:u32,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&LookupSidecarForHandle(&Handle),
			"restoreCustomTextEditorViewState",
			json!([Handle, StateID, 0]),
			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Releases a navigation view state through
	/// `$releaseCustomTextEditorViewState`.
	pub async fn ReleaseCustomTextEditorViewState(
		&self,

		Handle:String,

		StateID:u32,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		IPCProvider
			.SendNotificationToSideCar(
				LookupSidecarForHandle(&Handle),
				format!(
					"{}$releaseCustomTextEditorViewState",
					Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
				),
				json!([Handle, StateID]),
			)
			.await?;

		Ok(())
	}

	/// Reveals a custom-editor outline symbol through
	/// `$revealCustomEditorOutlineSymbol`.
	pub async fn RevealCustomEditorOutlineSymbol(
		&self,

		Handle:String,

		Version:u32,

		Symbol:u32,

		PreserveFocus:bool,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&LookupSidecarForHandle(&Handle),
			"revealCustomEditorOutlineSymbol",
			json!([Handle, Version, Symbol, PreserveFocus]),
			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Resolves an inline custom-editor diff through
	/// `$resolveCustomEditorInlineDiff`.
	pub async fn ResolveCustomEditorInlineDiff(
		&self,

		ViewType:String,

		OriginalResource:Url,

		ModifiedResource:Url,

		Handle:String,

		InitData:Value,

		Position:u32,
	) -> Result<Value, Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &OriginalResource, Some(&Handle))?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Original = OriginalResource.to_string();

		let Modified = ModifiedResource.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"resolveCustomEditorInlineDiff",
			json!([
				json!({ "external": Original }),
				json!({ "external": Modified }),
				Handle,
				ViewType,
				NormalizeCustomEditorInitData(InitData),
				Position,
				0
			]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Resolves a side-by-side custom-editor diff through
	/// `$resolveCustomEditorSideBySideDiff`.
	pub async fn ResolveCustomEditorSideBySideDiff(
		&self,

		ViewType:String,

		OriginalResource:Url,

		ModifiedResource:Url,

		WebviewHandles:Value,

		InitData:Value,

		Position:u32,
	) -> Result<Value, Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &OriginalResource, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Original = OriginalResource.to_string();

		let Modified = ModifiedResource.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"resolveCustomEditorSideBySideDiff",
			json!([
				json!({ "external": Original }),
				json!({ "external": Modified }),
				WebviewHandles,
				ViewType,
				InitData,
				Position,
				0
			]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
	}

	/// Disposes a custom document and its live webview panel.
	pub async fn DisposeCustomEditorDocument(
		&self,

		ViewType:String,

		ResourceURI:Url,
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
					"{}$disposeCustomDocument",
					Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
				),
				json!([json!({ "external": Resource }), ViewType.clone()]),
			)
			.await?;

		if let Some(State) = NoteCustomEditorDisposed(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
		) {
			self.RemoveCustomEditorDocumentMirror(&ViewType, &Resource);

			let _ = State;
		}

		Ok(())
	}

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

/// One edit recorded from the ext-host `$onDidEdit` relay.
#[derive(Clone, Debug)]
pub struct CustomEditorEdit {
	/// Ext-host edit id (`entry.addEdit`).
	pub EditID:u32,

	/// Optional edit label from the extension.
	pub Label:String,

	/// Millisecond timestamp when Mountain observed the edit.
	pub At:u64,
}

/// Full Mountain-side state for one custom editor document.
#[derive(Clone, Debug)]
pub struct CustomEditorDocumentState {
	/// Registered view type that owns the document.
	pub ViewType:String,

	/// Canonical resource URI string.
	pub Resource:String,

	/// Sidecar identifier that owns the provider.
	pub Sidecar:String,

	/// Live webview panel handle once resolved.
	pub Handle:Option<String>,

	/// Vanilla custom-editor init data from the last resolve.
	pub InitData:Value,

	/// Editor-group position from the last resolve.
	pub Position:u32,

	/// Current state-machine phase.
	pub Phase:CustomEditorPhase,

	/// Whether the document has unsaved edits.
	pub Dirty:bool,

	/// Whether the provider supports editing (`{ editable }`).
	pub IsEditable:bool,

	/// Whether the resolved webview panel is still live.
	pub WebviewLive:bool,

	/// Optional backup identifier from the open request.
	pub BackupIdentifier:Option<String>,

	/// Recorded edit ids/labels in document order.
	pub Edits:Vec<CustomEditorEdit>,

	/// Current edit cursor (`-1` when no edit is applied).
	pub CurrentEditIndex:i64,

	/// Edit cursor at the last save (`-1` before any save).
	pub SavePoint:i64,

	/// Last outline snapshot from `$onDidChangeCustomEditorOutline`.
	pub Outline:Option<Value>,

	/// Last selection snapshot from `$onDidChangeCustomTextEditorSelection`.
	pub Selection:Option<Value>,
}

impl CustomEditorDocumentState {
	/// Serializes the state for diagnostics and Sky payloads.
	pub fn ToValue(&self) -> Value {
		json!({
			"backupIdentifier": self.BackupIdentifier,
			"currentEditIndex": self.CurrentEditIndex,
			"dirty": self.Dirty,
			"edits": self.Edits.iter().map(|Edit| json!({
				"at": Edit.At,
				"editId": Edit.EditID,
				"label": Edit.Label,
			})).collect::<Vec<Value>>(),
			"handle": self.Handle,
			"initData": self.InitData,
			"isEditable": self.IsEditable,
			"outline": self.Outline,
			"phase": self.Phase.AsStr(),
			"position": self.Position,
			"resource": self.Resource,
			"savePoint": self.SavePoint,
			"selection": self.Selection,
			"sidecar": self.Sidecar,
			"viewType": self.ViewType,
			"webviewLive": self.WebviewLive,
		})
	}
}

/// Process-global custom-editor document state keyed by `<viewType>|<uri>`.
static CustomEditorDocuments:OnceLock<
	Mutex<BBTreeMap<String, CustomEditorDocumentState>>,
> = OnceLock::new();

/// Process-global provider options keyed by view type.
static CustomEditorProviderOptions:OnceLock<Mutex<BBTreeMap<String, Value>>> =
	OnceLock::new();

/// Returns the document state registry, initializing it on first use.
fn DocumentRegistry()
-> &'static Mutex<BBTreeMap<String, CustomEditorDocumentState>> {
	CustomEditorDocuments.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Returns the provider-options registry, initializing it on first use.
fn ProviderOptionsRegistry() -> &'static Mutex<BBTreeMap<String, Value>> {
	CustomEditorProviderOptions.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Runs `F` with the document registry locked.
fn WithDocuments<R>(
	F:impl FnOnce(&mut BBTreeMap<String, CustomEditorDocumentState>) -> R,
) -> R {
	let mut Guard = DocumentRegistry()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	F(&mut Guard)
}

/// Runs `F` with the provider-options registry locked.
fn WithProviderOptions<R>(
	F:impl FnOnce(&mut BBTreeMap<String, Value>) -> R,
) -> R {
	let mut Guard = ProviderOptionsRegistry()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	F(&mut Guard)
}

/// Returns the canonical state key for a view type and resource.
pub fn CustomEditorDocumentKey(ViewType:&str, Resource:&str) -> String {
	format!("{}|{}", ViewType, Resource)
}

/// Returns the current millisecond timestamp.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Builds a fresh `ResourceOpened` state for one document.
fn NewDocumentState(
	ViewType:&str,

	Resource:&str,

	Sidecar:&str,

	IsEditable:bool,
) -> CustomEditorDocumentState {
	CustomEditorDocumentState {
		BackupIdentifier:None,

		CurrentEditIndex:-1,

		Dirty:false,

		Edits:Vec::new(),

		Handle:None,

		InitData:json!({
			"active": false,
			"contentOptions": {},
			"options": {},
			"title": "",
		}),

		IsEditable,

		Outline:None,

		Phase:CustomEditorPhase::ResourceOpened,

		Position:0,

		Resource:Resource.to_string(),

		SavePoint:-1,

		Selection:None,

		Sidecar:Sidecar.to_string(),

		ViewType:ViewType.to_string(),

		WebviewLive:false,
	}
}

/// Emits one Sky event, logging (but not propagating) a failure.
fn EmitSky(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	Channel:&str,

	Payload:Value,
) {
	if let Err(Error) = ApplicationHandle.emit(Channel, Payload) {
		dev_log!(
			"extensions",
			"warn: [CustomEditorProvider] emit {} failed: {}",
			Channel,
			Error
		);
	}
}

/// Builds the `CustomDocumentStateDTO` mirrored into `ApplicationState`.
pub fn CustomDocumentDTOOf(
	State:&CustomEditorDocumentState,
) -> Option<CustomDocumentStateDTO> {
	let URI = Url::parse(&State.Resource).ok()?;

	let mut DTO = CustomDocumentStateDTO::New(
		URI,
		State.ViewType.clone(),
		State.Sidecar.clone(),
		State.IsEditable,
	)
	.ok()?;

	DTO.BackupIdentifier = State.BackupIdentifier.clone();

	for Edit in &State.Edits {
		let _ = DTO.AddEdit(
			Edit.EditID,
			json!({ "at": Edit.At, "label": Edit.Label }),
		);
	}

	Some(DTO)
}

/// Returns whether `ViewType` has a registered custom editor provider.
pub fn IsCustomEditorProviderRegistered(ViewType:&str) -> bool {
	GetRegistry().contains_key(&ViewType.to_string())
}

/// Returns the stored options for a registered provider.
pub fn GetCustomEditorProviderOptions(ViewType:&str) -> Option<Value> {
	let Guard = ProviderOptionsRegistry()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.get_cloned(ViewType)
}

/// Records provider registration and its options.
pub fn NoteCustomEditorProviderRegistered(ViewType:&str, Options:Value) {
	WithProviderOptions(|Providers| {
		let _ = Providers.insert(ViewType.to_string(), Options);
	});
}

/// Records provider unregistration.
pub fn NoteCustomEditorProviderUnregistered(ViewType:&str) {
	WithProviderOptions(|Providers| {
		let _ = Providers.remove(&ViewType.to_string());
	});
}

/// Records `ResourceOpened` and returns the new state.
pub fn NoteCustomEditorDocumentOpened(
	ViewType:&str,

	Resource:&str,

	Sidecar:&str,

	IsEditable:bool,
) -> CustomEditorDocumentState {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State = NewDocumentState(ViewType, Resource, Sidecar, IsEditable);

	WithDocuments(|Documents| {
		let _ = Documents.insert(Key, State.clone());
	});

	State
}

/// Records `Resolved(handle, initData, position)` and marks the panel live.
pub fn NoteCustomEditorResolved(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,

	Handle:&str,

	InitData:Value,

	Position:u32,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			State.Handle = Some(Handle.to_string());

			State.InitData = InitData;

			State.Position = Position;

			State.Phase = CustomEditorPhase::Resolved;

			State.WebviewLive = true;

			let _ = Documents.insert(Key.clone(), State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"edits": [],
			"handle": State.Handle,
			"phase": State.Phase.AsStr(),
			"uri": Resource,
			"viewType": ViewType,
		}),
	);

	Some(State)
}

/// Records an edit, marks the document dirty and emits the Sky update.
pub fn NoteCustomEditorEdit(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,

	EditID:u32,

	Label:&str,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			if !State.Edits.iter().any(|Edit| Edit.EditID == EditID) {
				State.Edits.push(CustomEditorEdit {
					At:NowMillis(),
					EditID,
					Label:Label.to_string(),
				});
			}

			State.CurrentEditIndex = State.Edits.len() as i64 - 1;

			State.Phase = CustomEditorPhase::Edited;

			State.Dirty = true;

			let _ = Documents.insert(Key.clone(), State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"editId": EditID,
			"edits": [],
			"label": Label,
			"phase": State.Phase.AsStr(),
			"uri": Resource,
			"viewType": ViewType,
		}),
	);

	Some(State)
}

/// Records a content change, marks the document dirty and emits the Sky update.
pub fn NoteCustomEditorContentChange(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			State.Phase = CustomEditorPhase::Edited;

			State.Dirty = true;

			let _ = Documents.insert(Key.clone(), State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"edits": [],
			"phase": State.Phase.AsStr(),
			"uri": Resource,
			"viewType": ViewType,
		}),
	);

	Some(State)
}

/// Records the ext-host outline snapshot for the document owning `Handle`.
pub fn NoteCustomEditorOutline(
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

/// Records the ext-host text-editor selection snapshot for `Handle`.
pub fn NoteCustomEditorSelection(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	Handle:&str,

	Selection:Value,
) -> Option<CustomEditorDocumentState> {
	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let Entries:Vec<(String, CustomEditorDocumentState)> =
				Documents.range_cloned::<String, _>(..).collect();

			for (Key, mut State) in Entries {
				if State.Handle.as_deref() != Some(Handle) {
					continue;
				}

				State.Selection = Some(Selection);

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
			"phase": State.Phase.AsStr(),
			"selection": State.Selection,
			"uri": State.Resource,
			"viewType": State.ViewType,
		}),
	);

	Some(State)
}

/// Records a save (or save-as) and clears the dirty flag.
pub fn NoteCustomEditorSaved(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,

	TargetResource:Option<&str>,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			State.Phase = CustomEditorPhase::Saved;

			State.Dirty = false;

			State.SavePoint = State.CurrentEditIndex;

			if let Some(Target) = TargetResource {
				if !Target.is_empty() && Target != State.Resource {
					State.Resource = Target.to_string();

					let NewKey = CustomEditorDocumentKey(ViewType, Target);

					let _ = Documents.insert(NewKey, State.clone());

					let _ = Documents.remove(&Key);

					return Some(State);
				}
			}

			let _ = Documents.insert(Key, State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://customEditor/saved",
		json!({
			"resource": State.Resource,
			"targetResource": TargetResource,
			"viewType": State.ViewType,
		}),
	);

	Some(State)
}

/// Records an undone edit and its resulting dirty flag.
pub fn NoteCustomEditorUndone(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,

	EditID:u32,

	IsDirty:bool,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			State.Phase = CustomEditorPhase::Undone;

			State.Dirty = IsDirty;

			if let Some(Position) =
				State.Edits.iter().position(|Edit| Edit.EditID == EditID)
			{
				State.CurrentEditIndex = Position as i64 - 1;
			} else if State.CurrentEditIndex > -1 {
				State.CurrentEditIndex -= 1;
			}

			let _ = Documents.insert(Key, State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"editId": EditID,
			"edits": [],
			"phase": State.Phase.AsStr(),
			"uri": Resource,
			"viewType": ViewType,
		}),
	);

	Some(State)
}

/// Records a redone edit and its resulting dirty flag.
pub fn NoteCustomEditorRedone(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,

	EditID:u32,

	IsDirty:bool,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			State.Phase = CustomEditorPhase::Redone;

			State.Dirty = IsDirty;

			if let Some(Position) =
				State.Edits.iter().position(|Edit| Edit.EditID == EditID)
			{
				State.CurrentEditIndex = Position as i64;
			} else if State.CurrentEditIndex + 1 < State.Edits.len() as i64 {
				State.CurrentEditIndex += 1;
			}

			let _ = Documents.insert(Key, State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"editId": EditID,
			"edits": [],
			"phase": State.Phase.AsStr(),
			"uri": Resource,
			"viewType": ViewType,
		}),
	);

	Some(State)
}

/// Records a revert and resets the edit cursor to the save point.
pub fn NoteCustomEditorReverted(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			State.Phase = CustomEditorPhase::Reverted;

			State.Dirty = false;

			if State.SavePoint < 0 {
				State.Edits.clear();

				State.CurrentEditIndex = -1;
			} else {
				State.Edits.truncate((State.SavePoint + 1) as usize);

				State.CurrentEditIndex = State.SavePoint;
			}

			let _ = Documents.insert(Key, State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"edits": [],
			"phase": State.Phase.AsStr(),
			"reverted": true,
			"uri": Resource,
			"viewType": ViewType,
		}),
	);

	Some(State)
}

/// Removes one document state and emits the webview disposal event.
pub fn NoteCustomEditorDisposed(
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

/// Removes every document registered for `ViewType` and returns them.
pub fn DisposeCustomEditorDocumentsForViewType(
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

/// Returns one document state by view type and resource.
pub fn GetCustomEditorDocument(
	ViewType:&str,

	Resource:&str,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	WithDocuments(|Documents| Documents.get_cloned(&Key))
}

/// Returns every document state.
pub fn GetCustomEditorDocuments() -> Vec<CustomEditorDocumentState> {
	WithDocuments(|Documents| {
		Documents
			.range_cloned::<String, _>(..)
			.map(|(_, State)| State)
			.collect()
	})
}

/// Returns the document state owning a live webview handle.
pub fn GetCustomEditorDocumentByHandle(
	Handle:&str,
) -> Option<CustomEditorDocumentState> {
	WithDocuments(|Documents| {
		let Entries:Vec<(String, CustomEditorDocumentState)> =
			Documents.range_cloned::<String, _>(..).collect();

		Entries
			.into_iter()
			.map(|(_, State)| State)
			.find(|State| State.Handle.as_deref() == Some(Handle))
	})
}

/// Normalizes custom-editor init data to the vanilla panel shape.
fn NormalizeCustomEditorInitData(Value:Value) -> Value {
	let Raw = if Value.is_object() { Value } else { json!({}) };

	let mut Object = Raw.as_object().cloned().unwrap_or_default();

	let Active = Object.get("active").and_then(Value::as_bool).unwrap_or(false);

	let ContentOptions = Object
		.get("contentOptions")
		.or_else(|| Object.get("webviewOptions"))
		.cloned()
		.filter(Value::is_object)
		.unwrap_or_else(|| json!({}));

	let Options = Object
		.get("options")
		.or_else(|| Object.get("panelOptions"))
		.cloned()
		.filter(Value::is_object)
		.unwrap_or_else(|| json!({}));

	Object.insert("active".to_string(), json!(Active));

	Object.insert("contentOptions".to_string(), ContentOptions);

	Object.insert("options".to_string(), Options);

	if !Object.get("title").map(Value::is_string).unwrap_or(false) {
		Object.insert("title".to_string(), json!(""));
	}

	Value::Object(Object)
}

#[async_trait]
impl CustomEditor::Trait for MountainEnvironment {
	/// Registers a custom editor provider for `ViewType`.
	async fn RegisterCustomEditorProvider(
		&self,

		ViewType:String,

		_Options:Value,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"extensions",
			"[CustomEditorProvider] Registering provider for view type: {}",
			ViewType
		);

		// Validate ViewType is non-empty
		if ViewType.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ViewType".to_string(),
				Reason:"ViewType cannot be empty".to_string(),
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

		ViewType:String,
	) -> Result<(), Error_Common::Enum> {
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

			self.RemoveCustomEditorDocumentMirror(
				&State.ViewType,
				&State.Resource,
			);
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

		ViewType:String,

		ResourceURI:Url,
	) -> Result<(), Error_Common::Enum> {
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

		ViewType:String,

		ResourceURI:Url,

		WebviewPanelHandle:String,
	) -> Result<(), Error_Common::Enum> {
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
