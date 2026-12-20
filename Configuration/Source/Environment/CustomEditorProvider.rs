//! # Mountain::Environment::CustomEditorProvider: custom editor provider
//!
//! ## Contract
//!
//! - `CustomEditor::Trait` for `MountainEnvironment`: maintains a
//!   process-global `ViewType -> SidecarID` registry;
//!   `RegisterCustomEditorProvider` validates a non-empty `ViewType` and reads
//!   `sidecarId` from options (default `cocoon-main`);
//!   `UnregisterCustomEditorProvider` removes the entry.
//! - `OnSaveCustomDocument(<ViewType>, <ResourceURI>) -> Result<(),
//!   Error_Common::Enum>`: proxies `$onSaveCustomDocument` to Cocoon (30 s) and
//!   emits `sky://customEditor/saved` on success.
//! - `ResolveCustomEditor(<ViewType>, <ResourceURI>, <WebviewPanelHandle>) ->
//!   Result<(), Error_Common::Enum>`: sends a fire-and-forget
//!   `$resolveCustomEditor` notification to `cocoon-main`.
//! - `LookupSidecarForViewType(<ViewType>) -> String`: returns the registered
//!   sidecar or `cocoon-main`.
//! - Refuses empty `ViewType` (mechanism: `Result` returning
//!   `InvalidArgument`); save proxy failures become `IPCError` with the sidecar
//!   error text.
//!
//! ## Limits
//!
//! - `ResolveCustomEditor` does not route by `ViewType`: it always addresses
//!   `cocoon-main` rather than consulting `LookupSidecarForViewType`.
//! - The registry is process-global and not persisted.
//!
//! Cohesive mechanism: CustomEditorRegistry, LookupSidecarForViewType and the
//! CustomEditor::Trait impl share the process-wide view-type registry.

use std::sync::{Arc, OnceLock};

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
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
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
		let SidecarID = M!(_Options |> Key("sidecarId") |> Texted |> Or("cocoon-main") |> Genic);

		let IsNew = !GetRegistry().contains_key(&ViewType);

		let _ = GetRegistry().insert(ViewType.clone(), SidecarID.clone());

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

		// Workbench → extension save reverse-RPC. Cocoon's
		// `NotificationHandler.ts:781-810` already routes
		// `$onSaveCustomDocument` to the `customEditor.saveDocument`
		// emitter channel which fans out to whichever provider Cocoon's
		// `WindowNamespace.ts:188+` subscribed via `Subscribe(...)` at
		// `registerCustomEditorProvider` time. The extension's
		// `saveCustomDocument(document, cancellationToken)` callback
		// runs inside Cocoon - retrieves the edited content from the
		// webview, returns a `Thenable<void>` once the file has been
		// written. Mountain doesn't need to write the bytes itself; the
		// extension does that via its existing `vscode.workspace.fs`
		// shim which Cocoon already routes back into Mountain's
		// `FileSystem.WriteFile` IPC.
		//
		// Wire shape mirrors VS Code's
		// `vs/workbench/api/common/extHostCustom.ts::ExtHostCustomEditors`
		// `$onSaveCustomDocument` handler which expects positional args
		// `[CustomDocumentIdentifier, CancellationTokenID]`. Mountain
		// sends the resource URI as the document identifier (extension
		// stored the document under this key when it returned its
		// `CustomDocument` from `openCustomDocument`); the cancellation
		// token id is unused by our shim path and we send `0`.
		let run_time:Arc<ApplicationRunTime> = self
			.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone();

		let DocumentIdentifier = json!({
			"resource": { "external": ResourceURI.to_string() },
			"viewType": ViewType,
		});

		let RPCParameters = json!([DocumentIdentifier, 0]);

		match ProxyCocoon(
			&run_time,
			Target::Enum::ExtHostCustomEditors,
			"onSaveCustomDocument",
			RPCParameters,
			30_000,
		)
		.await
		.map_err(|e| Error_Common::Enum::IPCError { Description:e })
		{
			Ok(_) => {
				dev_log!(
					"extensions",
					"[CustomEditorProvider] OnSaveCustomDocument completed \
					 for '{}' at '{}'",
					ViewType,
					ResourceURI
				);

				let _ = self.ApplicationHandle.emit(
					"sky://customEditor/saved",
					json!({
						"resource": ResourceURI.to_string(),
						"viewType": ViewType,
					}),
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

	/// Asks `cocoon-main` to resolve a custom editor into `WebviewPanelHandle`.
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

		// 1. Address `cocoon-main` directly (no per-ViewType routing here).
		// 2. Send `$resolveCustomEditor` as a notification.
		// 3. The sidecar calls back to the host with `setHtml`, `postMessage`,
		//    etc. to populate the webview for `WebviewPanelHandle`.

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		let ResourceURIComponents =
			json!({ "external": ResourceURI.to_string() });

		let RPCMethod = format!(
			"{}$resolveCustomEditor",
			Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
		);

		let RPCParameters =
			json!([ResourceURIComponents, ViewType, WebviewPanelHandle]);

		// This is a fire-and-forget notification. The sidecar is expected to
		// call back to the host to populate the webview.
		IPCProvider
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				RPCMethod,
				RPCParameters,
			)
			.await
	}
}
