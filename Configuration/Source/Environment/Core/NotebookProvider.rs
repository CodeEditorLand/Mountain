//! # LibraryMountain::Environment::Core::NotebookProvider: `Notebook::WorkbenchNotebook` over the notebook feature state
//!
//! ## Contract
//!
//! - `OpenNotebookDocument`: registers (or returns) the notebook document in
//!   `ApplicationState.Feature.MainThread.Notebooks.Documents`, announces a
//!   newly created document to the extension host with
//!   `ExtHostNotebook$acceptDocumentAndEditorsDelta` (`addedDocuments` built by
//!   `MainThreadNotebooks::Document::NotebookModelAddData::Fn`), emits
//!   `sky://notebook/opened` and `sky://editor/openDocument` and returns the
//!   canonical `URL`. This is the live Mountain-origin owner of the ext-host
//!   open announcement: the MainThread notebook wire methods (`tryOpenNotebook`
//!   and friends) are stock-renderer-owned and refused by the Mountain
//!   ownership gate.
//! - `SaveNotebookDocument`: serializes the stored document through its
//!   matching serializer (`MainThreadNotebooks::Document::SaveNotebook::Fn` ->
//!   `ExtHostNotebook$notebookToData`) and sends the real bytes to Sky's
//!   `sky://workspace/save`; clears the dirty flag, marks `state: "saved"` and
//!   bumps the document version only after Sky acknowledges. Without a managed
//!   run time it falls back to the local state update.
//! - `ApplyNotebookDocumentChanges`: records the new version and the applied
//!   changes on the document, marks it dirty with `state: "edited"`; creates a
//!   minimal document when the notebook was not opened through this provider
//!   and clears the `synthetic` flag once real cells arrive.
//! - Document lifecycle state is stored in `Document.state`: `opened`
//!   (created), `hydrated` (serializer content stored by
//!   `MainThreadNotebooks::Document::HydrateNotebookFromEnvironment::Fn`),
//!   `edited` (`ApplyNotebookDocumentChanges`), `saved`
//!   (`SaveNotebookDocument`) and removed by the
//!   `MainThreadNotebooks::Kernel::CloseNotebook::Fn` effect.
//! - `RegisterNotebookSerializer` / `RegisterNotebookController` /
//!   `RegisterNotebookRenderer` / `RegisterNotebookCellStatusBarItemProvider` /
//!   `RegisterNotebookKernelSourceActionProvider` store their registrations in
//!   `Notebooks.{Serializers,Controllers,Renderers,CellStatusBarProviders,`
//!   `KernelSourceActionProviders}`.
//! - `CreateRendererMessaging` mints a handle from `Notebooks.NextMessagingID`
//!   and records the renderer association in `Notebooks.RendererMessages`.
//! - `GetNotebookDocuments` / `GetNotebookDocument` map the stored document
//!   JSON to `DTO::NotebookDocument` (cell index, kind, backing document URI,
//!   metadata and execution summary).
//! - Every `OnDid*` subscription records its `ListenerHandle` through
//!   `SubscriptionProvider::Subscribe` under the matching `notebooks.*`
//!   channel.
//!
//! ## Limits
//!
//! - Notebook execution and kernel lifecycle are stock-renderer-owned
//!   (`MainThreadNotebookKernels`); this provider exposes document state,
//!   registrations and the Mountain-origin `sky:notebook:*` helpers.
//! - Cell backing-document URIs are derived from the cell's `document`/
//!   `documentUri`/`uri` field or synthesized as `<notebook>#cell-<index>`.
//! - The `OnDid*` methods record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; Mountain-origin notebook delivery uses the live channels
//!   `sky://notebook/opened` (this provider and
//!   `MainThreadNotebooks::Document::HydrateNotebookFromEnvironment::Fn`),
//!   `sky://notebook/closed` (`Kernel::CloseNotebook::Fn`) and
//!   `sky://notebook/cell-status-bar` (`Document::ProvideCellStatusBar::Fn`).
//!   Stock `MainThreadNotebook*` owns the ext-host document/editor/kernel
//!   channels in native extension-host RPC.
//! - Serializer and cell-status-bar registrations are stored here; the reverse
//!   `$dataToNotebook`/`$notebookToData`/ `$provideNotebookCellStatusBarItems`
//!   calls are issued by `MainThreadNotebooks`'
//!   `tryOpenNotebook`/`tryShowNotebookDocument` and `OpenNotebookDocument`
//!   (`MainThreadNotebooks::Document::HydrateNotebookFromEnvironment::Fn`)
//!   hydration and status-bar helpers and by `SaveNotebookDocument`'s
//!   serialization, not by this provider directly; `MainThreadNotebooks` also
//!   releases each returned `cacheId` through
//!   `ExtHostNotebook$releaseNotebookCellStatusBarItems`.
//! - Hydration is limited to `file:` URIs (see
//!   `MainThreadNotebooks::Document::ReadNotebookBytes::Fn`): `file://` strings,
//!   `scheme: "file"` components and
//!   bare absolute paths are read through the file service. `untitled:`
//!   notebooks open empty (created by `tryCreateNotebook`), and
//!   `vscode-remote:`, `vscode-notebook-cell:`, `memfs:` and any other scheme
//!   are refused with a warning in the `ipc` log and stay empty. Extending
//!   hydration to a scheme requires a reader for that scheme in
//!   `MainThreadNotebooks::Document::ReadNotebookBytes::Fn`; the provider does
//!   not implement one.
//! - Cocoon's reverse table also maps `ExtHostNotebook$searchInNotebooks` and
//!   `ExtHostNotebookKernels$executeCells`/`$cancelCells` (with
//!   `notebook.*`/bare aliases) for Sky and workbench callers. The Common
//!   `Notebook::WorkbenchNotebook` now exposes `SearchInNotebooks`,
//!   `ExecuteCells` and `CancelCells`, and this provider forwards them to those
//!   routes. The compiled ext host has no `$provideNotebookDocumentBackups`
//!   method, so no route exists for it.
//! - Documents are never removed from `Notebooks.Documents` by this provider;
//!   no close-notebook operation exists in the Common
//!   `Notebook::WorkbenchNotebook` (the
//!   `MainThreadNotebooks::Kernel::CloseNotebook::Fn` effect evicts them
//!   instead).
//! - `SearchInNotebooks` returns the ext host's opaque reply; `ExecuteCells`
//!   and `CancelCells` are fire-and-result requests whose reply is discarded. A
//!   failed or timed-out reverse request becomes `IPCError`. Sky can still
//!   invoke the same routes directly through `cocoon:request`.

#[async_trait]
impl Notebook::WorkbenchNotebook for MountainEnvironment {
	/// Opens (or returns) the notebook document at `URI`.
	async fn OpenNotebookDocument(
		&self,

		URI: Url,

		Options: Option<Value>,
	) -> Result<Url, Error_Common::ErrorCommon> {
		let Key = URI.to_string();

		let State = &self.ApplicationState.Feature.MainThread.Notebooks;

		let mut Added = false;

		if !State.Documents.Contains(&Key) {
			Added = true;

			let Options = Options.unwrap_or_else(|| json!({}));

			let ViewType = Options
				.get("viewType")
				.or_else(|| Options.get("notebookType"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			crate::MainThreadWrite!(
				State.Documents,
				Insert(
					Key.clone(),
					json!({
						"cells": Options
					.pointer("/content/cells")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default(),
						"dirty": false,
						"metadata": Options
					.pointer("/content/metadata")
					.cloned()
					.unwrap_or_else(|| json!({})),
						"state": "opened",
						"uri": Key.clone(),
						"version": 1,
						"viewType": ViewType,
					}),
				)
			);
		}

		// Hydrate a file-backed notebook through the matching registered
		// serializer (bytes read via the file service) before announcing it.
		let URIValue = json!(Key);

		{
			let ViewType = State
				.Documents
				.Get(&Key)
				.and_then(|Document| {
					Document
						.get("viewType")
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.unwrap_or_default();

			let _ = crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::HydrateNotebookFromEnvironment::Fn(
				self,

				&Key,

				&URIValue,

				&ViewType,
			)
			.await;
		}

		// Announce a newly created document to the extension host so
		// `onDidOpenNotebookDocument` fires there with the hydrated cells. The
		// MainThread `tryOpenNotebook` arm that used to own this announcement
		// is refused by the stock-renderer ownership gate; this provider is the
		// live owner for the Mountain-origin `Notebook::WorkbenchNotebook`
		// path.
		if Added {
			let Document = State.Documents.Get(&Key).unwrap_or(Value::Null);

			let _ = crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Transport::NotifyExtHost::Fn(
				"ExtHostNotebook$acceptDocumentAndEditorsDelta",

				json!({
					"value": {
						"addedDocuments": [
							crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::NotebookModelAddData::Fn(
								&Document,

								&URIValue,

								&Key,
							)
						],
					},
				}),
			)
			.await;
		}

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::EditorOpenDocument.AsStr(),
			json!({ "uri": Key.clone(), "viewColumn": Value::Null }),
		);

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::NotebookOpened.AsStr(),
			json!({
				"cells": State
					.Documents
					.Get(&Key)
					.and_then(|Document| Document.get("cells").cloned())
					.unwrap_or_else(|| json!([])),
				"metadata": State
					.Documents
					.Get(&Key)
					.and_then(|Document| Document.get("metadata").cloned())
					.unwrap_or_else(|| json!({})),
				"uri": Key.clone(),
				"viewType": State
					.Documents
					.Get(&Key)
					.and_then(|Document| Document
						.get("viewType")
						.and_then(Value::as_str)
						.map(str::to_string))
					.unwrap_or_default(),
			}),
		);

		Ok(URI)
	}

	/// Marks the notebook document saved and bumps its version.
	async fn SaveNotebookDocument(
		&self,

		URI: Url,
	) -> Result<bool, Error_Common::ErrorCommon> {
		let Key = URI.to_string();

		if let Some(RunTime) = self
			.ApplicationHandle
			.try_state::<Arc<ApplicationRunTime>>()
			.map(|State| State.inner().clone())
		{
			return crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::SaveNotebook::Fn(
				&RunTime,

				&json!(Key),
			)
			.await
			.map_err(|Error| Error_Common::ErrorCommon::IPCError {
				Description:format!(
					"Notebook.SaveNotebookDocument failed: {}",

					Error
				),
			});
		}

		Ok(crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.Notebooks).Documents,
			Update(&Key, |Document| {
				if let Some(Object) = Document.as_object_mut() {
					Object.insert("dirty".to_string(), json!(false));

					Object.insert("state".to_string(), json!("saved"));

					let Version = Object
						.get("version")
						.and_then(Value::as_i64)
						.unwrap_or(0)
						+ 1;

					Object.insert("version".to_string(), json!(Version));
				}
			})
		))
	}

	/// Records a batch of notebook document changes.
	async fn ApplyNotebookDocumentChanges(
		&self,

		URI: Url,

		Version: i64,

		Changes: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Key = URI.to_string();

		let State = &self.ApplicationState.Feature.MainThread.Notebooks;

		if !State.Documents.Contains(&Key) {
			crate::MainThreadWrite!(
				State.Documents,
				Insert(
					Key.clone(),
					json!({
						"cells": [],
						"dirty": false,
						"metadata": {},
						"state": "opened",
						"uri": Key.clone(),
						"version": 1,
						"viewType": "",
					}),
				)
			);
		}

		crate::MainThreadWrite!(
			State.Documents,
			Update(&Key, move |Document| {
				if let Some(Object) = Document.as_object_mut() {
					Object.insert("version".to_string(), json!(Version));

					Object.insert("lastChanges".to_string(), Changes.clone());

					Object.insert("dirty".to_string(), json!(true));

					Object.insert("state".to_string(), json!("edited"));

					if let Some(Cells) =
						Changes.get("cells").and_then(Value::as_array)
					{
						Object.insert("cells".to_string(), json!(Cells));

						// Real cell data arrived for a document created on
						// demand by `createExecution`; stop appending synthetic
						// cells for unknown handles.
						Object.remove("synthetic");
					}
				}
			})
		);

		Ok(())
	}

	/// Registers a notebook serializer keyed by its provider handle.
	async fn RegisterNotebookSerializer(
		&self,

		NotebookType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Err(Refusal) = self
			.ApplicationState
			.Feature
			.MainThread
			.Notebooks
			.Registrations
			.Replace_Notebook(
				&format!("serializer:{}", ProviderHandle),
				&SideCarIdentifier,
			) {
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType: "NotebookSerializer".to_string(),

				Reason: Refusal.Message,
			});
		}

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Notebooks.Serializers,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"notebookType": NotebookType,
					"options": Options,
					"sidecar": SideCarIdentifier,
					"viewType": NotebookType,
				}),
			)
		);

		Ok(())
	}

	/// Registers a notebook controller.
	async fn RegisterNotebookController(
		&self,

		NotebookType: String,

		ControllerID: String,

		Label: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Err(Refusal) = self
			.ApplicationState
			.Feature
			.MainThread
			.Notebooks
			.Registrations
			.Replace_Notebook(
				&format!("controller:{}", ControllerID),
				"Mountain/Notebooks",
			) {
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType: "NotebookController".to_string(),

				Reason: Refusal.Message,
			});
		}

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Notebooks.Controllers,
			Insert(
				ControllerID.clone(),
				json!({
					"controllerID": ControllerID,
					"label": Label,
					"notebookType": NotebookType,
				}),
			)
		);

		Ok(())
	}

	/// Registers a notebook output renderer.
	async fn RegisterNotebookRenderer(
		&self,

		RendererID: String,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Err(Refusal) = self
			.ApplicationState
			.Feature
			.MainThread
			.Notebooks
			.Registrations
			.Replace_Notebook(
				&format!("renderer:{}", RendererID),
				"Mountain/Notebooks",
			) {
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType: "NotebookRenderer".to_string(),

				Reason: Refusal.Message,
			});
		}

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Notebooks.Renderers,
			Insert(
				RendererID.clone(),
				json!({
					"options": Options,
					"rendererId": RendererID,
				}),
			)
		);

		Ok(())
	}

	/// Registers a notebook cell status-bar item provider.
	async fn RegisterNotebookCellStatusBarItemProvider(
		&self,

		NotebookType: String,

		ProviderHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Err(Refusal) = self
			.ApplicationState
			.Feature
			.MainThread
			.Notebooks
			.Registrations
			.Replace_Notebook(
				&format!("statusbar:{}", ProviderHandle),
				"Mountain/Notebooks",
			) {
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType: "NotebookCellStatusBarProvider".to_string(),

				Reason: Refusal.Message,
			});
		}

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Notebooks
				.CellStatusBarProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"notebookType": NotebookType,
				}),
			)
		);

		Ok(())
	}

	/// Registers a notebook kernel source-action provider.
	async fn RegisterNotebookKernelSourceActionProvider(
		&self,

		NotebookType: String,

		ProviderHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Err(Refusal) = self
			.ApplicationState
			.Feature
			.MainThread
			.Notebooks
			.Registrations
			.Replace_Notebook(
				&format!("kernel:{}", ProviderHandle),
				"Mountain/Notebooks",
			) {
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType: "NotebookKernelSourceActionProvider".to_string(),

				Reason: Refusal.Message,
			});
		}

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Notebooks
				.KernelSourceActionProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"notebookType": NotebookType,
				}),
			)
		);

		Ok(())
	}

	/// Creates renderer messaging for `RendererID` and returns its handle.
	async fn CreateRendererMessaging(
		&self,

		RendererID: String,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Notebooks;

		let Handle = crate::MainThreadNext!(State.NextMessagingID) as u32;

		crate::MainThreadWrite!(
			State.RendererMessages,
			Insert(
				Handle.to_string(),
				json!({
					"handle": Handle,
					"messages": [],
					"rendererId": RendererID,
				}),
			)
		);

		Ok(Handle)
	}

	/// Returns every open notebook document.
	async fn GetNotebookDocuments(
		&self,
	) -> Result<Vec<NotebookDocument>, Error_Common::ErrorCommon> {
		let Registry =
			&self.ApplicationState.Feature.MainThread.Notebooks.Documents;

		let Documents: Vec<(String, Value)> = Registry
			.Keys()
			.into_iter()
			.filter_map(|Key| {
				Registry.Get(&Key).map(|Document| (Key, Document))
			})
			.collect();

		Ok(Documents
			.iter()
			.map(|(Key, Document)| NotebookDocumentOf::Fn(Key, Document))
			.collect())
	}

	/// Returns the notebook document at `URI`, or `None`.
	async fn GetNotebookDocument(
		&self,

		URI: Url,
	) -> Result<Option<NotebookDocument>, Error_Common::ErrorCommon> {
		let Key = URI.to_string();

		let Path = URI.path().to_string();

		let State = &self.ApplicationState.Feature.MainThread.Notebooks;

		if let Some(Document) = State.Documents.Get(&Key) {
			return Ok(Some(NotebookDocumentOf::Fn(&Key, &Document)));
		}

		let Documents: Vec<(String, Value)> = State
			.Documents
			.Keys()
			.into_iter()
			.filter_map(|DocumentKey| {
				State
					.Documents
					.Get(&DocumentKey)
					.map(|Document| (DocumentKey, Document))
			})
			.collect();

		for (DocumentKey, Document) in Documents {
			if DocumentKey == Path {
				return Ok(Some(NotebookDocumentOf::Fn(
					&DocumentKey,
					&Document,
				)));
			}

			if let Some(DocumentURI) = Document.get("uri") {
				if DocumentURI.as_str() == Some(Key.as_str())
					|| DocumentURI.get("path").and_then(Value::as_str)
						== Some(Path.as_str())
				{
					return Ok(Some(NotebookDocumentOf::Fn(
						&DocumentKey,
						&Document,
					)));
				}
			}
		}

		Ok(None)
	}

	/// Subscribes to notebook-open events.
	async fn OnDidOpenNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"notebooks.onDidOpenNotebookDocument",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to notebook-change events.
	async fn OnDidChangeNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"notebooks.onDidChangeNotebookDocument",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to notebook will-save events.
	async fn OnWillSaveNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"notebooks.onWillSaveNotebookDocument",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to notebook save events.
	async fn OnDidSaveNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"notebooks.onDidSaveNotebookDocument",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to notebook-close events.
	async fn OnDidCloseNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"notebooks.onDidCloseNotebookDocument",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to notebook cell execution-state changes.
	async fn OnDidChangeNotebookCellExecutionState(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"notebooks.onDidChangeNotebookCellExecutionState",
			ListenerHandle,
		);

		Ok(())
	}

	/// Searches notebook providers through the ext host's `$searchInNotebooks`
	/// route and returns its opaque reply.
	async fn SearchInNotebooks(
		&self,

		Handle: u32,

		TextQuery: Value,

		ViewTypeFileTargets: Value,

		OtherViewTypeFileTargets: Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",
			"ExtHostNotebook$searchInNotebooks".to_string(),
			json!([
				Handle,
				TextQuery,
				ViewTypeFileTargets,
				OtherViewTypeFileTargets
			]),
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Notebook.SearchInNotebooks failed: {}",
					Error
				),
			}
		})
	}

	/// Executes cells through the ext host's `$executeCells` route.
	async fn ExecuteCells(
		&self,

		KernelHandle: u32,

		NotebookURI: String,

		CellHandles: Vec<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",
			"ExtHostNotebookKernels$executeCells".to_string(),
			json!([KernelHandle, NotebookURI, CellHandles]),
			5000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!("Notebook.ExecuteCells failed: {}", Error),
			}
		})
	}

	/// Cancels cells through the ext host's `$cancelCells` route.
	async fn CancelCells(
		&self,

		KernelHandle: u32,

		NotebookURI: String,

		CellHandles: Vec<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",
			"ExtHostNotebookKernels$cancelCells".to_string(),
			json!([KernelHandle, NotebookURI, CellHandles]),
			5000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!("Notebook.CancelCells failed: {}", Error),
			}
		})
	}
}

/// NotebookDocumentOf.
#[path = "NotebookProvider/NotebookDocumentOf.rs"]
pub mod NotebookDocumentOf;

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Notebook,
	Notebook::DTO::{
		Cell::{
			NotebookCell::CellNotebookCell as NotebookCell,
			NotebookCellKind::CellNotebookCellKind as NotebookCellKind,
		},
		Document::NotebookDocument::DocumentNotebookDocument as NotebookDocument,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;
use url::Url;

use super::{MountainEnvironment, SubscriptionProvider};
use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
