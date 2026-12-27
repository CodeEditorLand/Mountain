//! # CreateEffectForRequest::SCM::CreateEffect: source-control effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for a matched SCM method and returns `None` otherwise.
//! - The arms and limits are specified by the parent `SCM` contract: the legacy
//!   provider methods, the main-thread SCM methods, the workbench callback
//!   methods, the quick-diff methods and the diff aliases.
//! - Refuses any other method with `None` (mechanism: `match` fallthrough).
//!
//! ## Limits
//!
//! - Does not claim methods itself; the parent `Matches::Fn` predicate decides
//!   what reaches this leaf.
//! - Other `$scm:*` names match `Matches::Fn` but have no arm here and return
//!   `None`.
//! - `$scm:updateSourceControl` persists count/commitTemplate/
//!   acceptInputCommand through the provider trait but the remaining
//!   `SCMProviderFeatures` only travel to Sky; they are not retained for
//!   replay.
//! - Quick-diff, history-provider and artifact-provider data callbacks to the
//!   extension host are not invoked from here; Sky's SCM shim calls them
//!   through Cocoon's `cocoon:request` reverse routes.
//! - The workbench callback arms do not validate provider/group/resource
//!   handles before dispatching: the ext host answers `undefined` for an
//!   unknown source control or group, and the helpers log unknown providers.

/// Builds the source-control effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when a legacy source-control provider
/// call fails; the diff and main-thread arms log and return `null` on a failed
/// request.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	dev_log!("scm", "[SCM] CreateEffect method={}", MethodName);

	match MethodName {
		"$scm:createSourceControl" => {
			effect!(run_time, {
				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				let resource = ValAt(&Parameters, 0);

				M!(provider
					.CreateSourceControl(resource)
					.await
					.map(|handle| json!(handle))
					|> Text)
			})
		},

		"$scm:updateSourceControl" => {
			effect!(run_time, {
				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				let Handle = I64At(&Parameters, 0) as u32;

				let Update = ValAt(&Parameters, 1);

				if Update.is_object() {
					M!(provider
					.UpdateSourceControl(Handle, Update.clone())
					.await |> Best_Effort(|Error| dev_log!(
						"scm",

						"warn: [SCM] UpdateSourceControl failed for \
						 handle {}: {:?}",
						Handle,

						Error
					)));
				}

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"updateSourceControl",
					json!({
						"features": Update,
						"handle": Handle,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:updateGroup" => {
			effect!(run_time, {
				// Main-thread spelling:
				// `$updateGroup(sourceControlHandle, handle, features)`.
				if Parameters.as_array().map(|Array| Array.len()).unwrap_or(0)
					>= 3
				{
					let SCMHandle = I64At(&Parameters, 0) as u32;

					let GroupHandle = I64At(&Parameters, 1) as u32;

					let Features = ValAt(&Parameters, 2);

					let Result = super::Transport::Command::Fn(
						&run_time.Environment,
						"updateGroup",
						json!({
							"features": Features,
							"groupHandle": GroupHandle,
							"scmHandle": SCMHandle,
						}),
					)
					.await;

					return Ok(Result);
				}

				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				let Handle = I64At(&Parameters, 0) as u32;

				let group_data = ValAt(&Parameters, 1);

				M!(provider
					.UpdateSourceControlGroup(Handle, group_data)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$scm:registerInputBox" => {
			effect!(run_time, {
				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				let Handle = I64At(&Parameters, 0) as u32;

				let Options = ValAt(&Parameters, 1);

				M!(provider
					.RegisterInputBox(Handle, Options)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// ---- Main-thread SCM registration / updates -----------------------
		"$scm:registerSourceControl" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let ParentHandle = ValAt(&Parameters, 1);

				let ID = StringAt(&Parameters, 2);

				let Label = StringAt(&Parameters, 3);

				let RootURI = ValAt(&Parameters, 4);

				let IconPath = ValAt(&Parameters, 5);

				let InputBoxDocumentURI = ValAt(&Parameters, 6);

				let RootURIStr = super::URI::RootURIString::Fn(&RootURI);

				// A fresh registration starts a new retained command log for
				// this handle; drop anything left from an earlier provider
				// instance before replaying future groups/resources.
				super::Replay::Forget(Handle).await;

				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				M!(provider
				.CreateSourceControl(json!({
					"handle": Handle,
					"id": ID,
					"iconPath": &IconPath,
					"inputBoxDocumentUri": &InputBoxDocumentURI,
					"label": Label,
					"parentHandle": &ParentHandle,
					"rootUri": RootURIStr,
				}))
				.await |> Best_Effort(|Error| dev_log!(
					"scm",

					"warn: [SCM] CreateSourceControl failed for handle \
					 {}: {:?}",
					Handle,

					Error
				)));

				let Result = super::Transport::SkyRequest::Fn(
					&run_time.Environment,
					"sky://scm/register",
					json!({
						"extensionId": "",
						"handle": Handle,
						"iconPath": IconPath,
						"inputBoxDocumentUri": InputBoxDocumentURI,
						"label": Label,
						"parentHandle": ParentHandle,
						"rootUri": RootURIStr,
						"scmID": ID,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:unregisterSourceControl" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				M!(provider.DisposeSourceControl(Handle).await |> Best_Effort(|Error| dev_log!(
					"scm",

					"warn: [SCM] DisposeSourceControl failed for handle \
					 {}: {:?}",
					Handle,

					Error
				)));

				// Only clear the log owned by the generation observed here; a
				// late unregister must not wipe a newer registration that
				// reused the same handle.
				super::Replay::ForgetIfCurrent(Handle).await;

				let Result = super::Transport::SkyRequest::Fn(
					&run_time.Environment,
					"sky://scm/unregister",
					json!({ "handle": Handle }),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:registerGroups" => {
			effect!(run_time, {
				let SCMHandle = I64At(&Parameters, 0) as u32;

				let Groups = ValAt(&Parameters, 1);

				let Splices = ValAt(&Parameters, 2);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"registerGroups",
					json!({
						"groups": Groups,
						"scmHandle": SCMHandle,
						"splices": Splices,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:updateGroupLabel" => {
			effect!(run_time, {
				let SCMHandle = I64At(&Parameters, 0) as u32;

				let GroupHandle = I64At(&Parameters, 1) as u32;

				let Label = StringAt(&Parameters, 2);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"updateGroupLabel",
					json!({
						"groupHandle": GroupHandle,
						"label": Label,
						"scmHandle": SCMHandle,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:unregisterGroup" => {
			effect!(run_time, {
				let SCMHandle = I64At(&Parameters, 0) as u32;

				let GroupHandle = I64At(&Parameters, 1) as u32;

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"unregisterGroup",
					json!({
						"groupHandle": GroupHandle,
						"scmHandle": SCMHandle,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:spliceResourceStates" => {
			effect!(run_time, {
				let SCMHandle = I64At(&Parameters, 0) as u32;

				let Splices = ValAt(&Parameters, 1);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"spliceResourceStates",
					json!({
						"scmHandle": SCMHandle,
						"splices": Splices,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		// ---- Main-thread input box ---------------------------------------
		"$scm:setInputBoxValue" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Value_ = StringAt(&Parameters, 1);

				// Persist the extension-written value on the Mountain provider
				// so `GetSourceControls` / replay see the real input-box state.
				// This writes state only: emitting `SCMProviderChanged` here
				// would make Sky's provider-changed handler reset the SCM input
				// model (clearing undo history) before the command below runs.
				#[cfg(not(feature = "ReactorDiagnostics"))]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxValue::Fn(
						&run_time.Environment,

						Handle,

						Value_.clone(),
					);

				#[cfg(feature = "ReactorDiagnostics")]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxValue::Fn(
						&run_time.Environment,

						Handle,

						Value_.clone(),
					)
					.await;

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"setInputBoxValue",
					json!({ "handle": Handle, "value": Value_ }),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:setInputBoxPlaceholder" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Placeholder = StringAt(&Parameters, 1);

				#[cfg(not(feature = "ReactorDiagnostics"))]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxPlaceholder::Fn(
						&run_time.Environment,

						Handle,

						Placeholder.clone(),
					);

				#[cfg(feature = "ReactorDiagnostics")]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxPlaceholder::Fn(
						&run_time.Environment,

						Handle,

						Placeholder.clone(),
					)
					.await;

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"setInputBoxPlaceholder",
					json!({ "handle": Handle, "placeholder": Placeholder }),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:setInputBoxEnablement" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Enabled = BoolAt(&Parameters, 1);

				#[cfg(not(feature = "ReactorDiagnostics"))]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxEnablement::Fn(
						&run_time.Environment,

						Handle,

						Enabled,
					);

				#[cfg(feature = "ReactorDiagnostics")]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxEnablement::Fn(
						&run_time.Environment,

						Handle,

						Enabled,
					)
					.await;

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"setInputBoxEnablement",
					json!({ "enabled": Enabled, "handle": Handle }),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:setInputBoxVisibility" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Visible = BoolAt(&Parameters, 1);

				#[cfg(not(feature = "ReactorDiagnostics"))]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxVisibility::Fn(
						&run_time.Environment,

						Handle,

						Visible,
					);

				#[cfg(feature = "ReactorDiagnostics")]
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxVisibility::Fn(
						&run_time.Environment,

						Handle,

						Visible,
					)
					.await;

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"setInputBoxVisibility",
					json!({ "handle": Handle, "visible": Visible }),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:setValidationProviderIsEnabled" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Enabled = BoolAt(&Parameters, 1);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"setValidationProviderIsEnabled",
					json!({ "enabled": Enabled, "handle": Handle }),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:showValidationMessage" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Message = ValAt(&Parameters, 1);

				let Kind = ValAt(&Parameters, 2);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"showValidationMessage",
					json!({
						"handle": Handle,
						"message": Message,
						"type": Kind,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		// ---- Workbench -> ext-host SCM callbacks --------------------------
		//
		// Sky's SCM shim calls these through `DispatchFrontendCommand` when the
		// workbench input box changes, the focused repository changes, or a
		// resource row is opened. Mountain updates its provider state and
		// forwards the vanilla `ExtHostSCM` callback to `cocoon-main`.
		"$scm:onInputBoxValueChange" => {
			effect!(run_time, {
				let Handle =
					super::Params::HandleParamOf::Fn(&Parameters, "handle", 0);

				let Value_ =
					super::Params::StringParamOf::Fn(&Parameters, "value", 1);

				let Result =
					crate::Environment::SourceControlManagementProvider::OnInputBoxValueChange::Fn(
						&run_time.Environment,

						Handle,

						Value_,
					)
					.await
					.map_err(|Error| format!("{:?}", Error))?;

				Ok(Result)
			})
		},

		"$scm:setSelectedSourceControl" => {
			effect!(run_time, {
				let Handle = super::Params::OptionalHandleParamOf::Fn(
					&Parameters,
					"handle",
					0,
				);

				let Result =
					crate::Environment::SourceControlManagementProvider::SetSelectedSourceControl::Fn(
						&run_time.Environment,

						Handle,
					)
					.await
					.map_err(|Error| format!("{:?}", Error))?;

				Ok(Result)
			})
		},

		"$scm:executeResourceCommand" => {
			effect!(run_time, {
				let Handle =
					super::Params::HandleParamOf::Fn(&Parameters, "handle", 0);

				let GroupHandle = super::Params::HandleParamOf::Fn(
					&Parameters,
					"groupHandle",
					1,
				);

				let ResourceHandle = super::Params::HandleParamOf::Fn(
					&Parameters,
					"resourceHandle",
					2,
				);

				let PreserveFocus = super::Params::BoolParamOf::Fn(
					&Parameters,
					"preserveFocus",
					3,
				);

				let Result =
					crate::Environment::SourceControlManagementProvider::ExecuteResourceCommand::Fn(
						&run_time.Environment,

						Handle,

						GroupHandle,

						ResourceHandle,

						PreserveFocus,
					)
					.await
					.map_err(|Error| format!("{:?}", Error))?;

				Ok(Result)
			})
		},

		// ---- Main-thread history / artifact notifications ----------------
		"$scm:onDidChangeHistoryProviderCurrentHistoryItemRefs" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let HistoryItemRef = ValAt(&Parameters, 1);

				let HistoryItemRemoteRef = ValAt(&Parameters, 2);

				let HistoryItemBaseRef = ValAt(&Parameters, 3);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"onDidChangeHistoryProviderCurrentHistoryItemRefs",
					json!({
						"handle": Handle,
						"historyItemBaseRef": HistoryItemBaseRef,
						"historyItemRef": HistoryItemRef,
						"historyItemRemoteRef": HistoryItemRemoteRef,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:onDidChangeHistoryProviderHistoryItemRefs" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let HistoryItemRefs = ValAt(&Parameters, 1);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"onDidChangeHistoryProviderHistoryItemRefs",
					json!({
						"handle": Handle,
						"historyItemRefs": HistoryItemRefs,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:onDidChangeArtifacts" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Groups = ValAt(&Parameters, 1);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"onDidChangeArtifacts",
					json!({ "groups": Groups, "handle": Handle }),
				)
				.await;

				Ok(Result)
			})
		},

		// ---- Quick-diff main-thread methods -------------------------------
		"$scm:registerQuickDiffProvider" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Selector = ValAt(&Parameters, 1);

				let ID = StringAt(&Parameters, 2);

				let Label = StringAt(&Parameters, 3);

				let RootURI = ValAt(&Parameters, 4);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"registerQuickDiffProvider",
					json!({
						"handle": Handle,
						"id": ID,
						"label": Label,
						"rootUri": RootURI,
						"selector": Selector,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:unregisterQuickDiffProvider" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"unregisterQuickDiffProvider",
					json!({ "handle": Handle }),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:createSourceControlDiffInformation" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let URI = ValAt(&Parameters, 1);

				let IncludeChatEdits = ValAt(&Parameters, 2);

				// Remember the handle -> resource mapping so the Sky diff
				// editor feed (`sky:editor:diffInformationChanged`) can emit
				// `ExtHostQuickDiff$acceptSourceControlDiffInformation` for
				// the matching modified resource.
				let _ = crate::MainThreadWrite!(
					run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Editors
						.DiffInformation,
					Insert(
						format!("quickDiff:{}", Handle),
						json!({
							"handle": Handle,
							"includeChatEdits": IncludeChatEdits.clone(),
							"uri": URI.clone(),
						}),
					)
				);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"createSourceControlDiffInformation",
					json!({
						"handle": Handle,
						"includeChatEdits": IncludeChatEdits,
						"uri": URI,
					}),
				)
				.await;

				Ok(Result)
			})
		},

		"$scm:disposeSourceControlDiffInformation" => {
			effect!(run_time, {
				let Handle = I64At(&Parameters, 0) as u32;

				let _ = crate::MainThreadWrite!(
					run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Editors
						.DiffInformation,
					Remove(&format!("quickDiff:{}", Handle))
				);

				let Result = super::Transport::Command::Fn(
					&run_time.Environment,
					"disposeSourceControlDiffInformation",
					json!({ "handle": Handle }),
				)
				.await;

				Ok(Result)
			})
		},

		// `vscode.diff` is the canonical command the vscode.git extension
		// calls when the user clicks a staged or unstaged file in the SCM
		// sidebar. It receives three positional args:
		//   [0] leftUri   - the "before" URI  (e.g. git://...?HEAD)
		//   [1] rightUri  - the "after"  URI  (e.g. the working-tree file)
		//   [2] title     - string label shown in the editor tab
		//
		// Without this arm the command falls through to the Unknown-method
		// error branch, Mountain logs a warn, the extension's awaited
		// promise rejects, and the diff editor never opens.
		//
		// We forward the full parameter array to Sky on
		// `sky://editor/diff` as a round-trip request so the extension's
		// `await commands.executeCommand("vscode.diff", ...)` resolves when
		// the workbench has actually opened the diff editor.
		//
		// `$scm:openDiff` is an older alias emitted by some extension
		// versions; we handle it identically.
		//
		// `git.openChange` / `git.openFile` are the actual command IDs
		// the built-in vscode.git extension uses as the `.command` field
		// on its resource state entries - clicking a changed file in the
		// SCM sidebar dispatches one of these. We alias them onto the
		// same diff-forward path so the diff editor opens.
		//
		// `Matches` claims `vscode.diff`, `$scm:openDiff`, the `$scm:` prefix
		// and the two `git.*` command ids (also listed in the generated
		// `EffectClaims` table so the dispatcher routes them here).
		"vscode.diff" | "$scm:openDiff" | "git.openChange" | "git.openFile" => {
			effect!(run_time, {
				dev_log!(
					"scm",
					"[SCM] diff forwarding to sky://editor/diff params={:?}",
					Parameters
				);

				match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
					&run_time.Environment,

					"sky://editor/diff",

					Parameters,
				)
				.await
				{
					Ok(Result) => Ok(Result),
					Err(Error) => {
						dev_log!(
							"scm",

							"warn: [SCM] vscode.diff sky://editor/diff did not answer ({:?}); returning null",

							Error
						);

						Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::Struct::New("Effect:SCM"))
					},
				}
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{Environment::Requires::Trait as _, SourceControlManagement};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::Struct,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			Flag::BoolAt::Fn as BoolAt,
			Number::I64At::Fn as I64At,
			Text::StringAt::Fn as StringAt,
			Value::ValAt::Fn as ValAt,
		},
		MappedEffectType::MappedEffect::Type as MappedEffect,
	},
	dev_log,
};
