//! # CreateEffectForRequest::SCM: the source-control methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `vscode.diff`, `$scm:openDiff`,
//!   `git.openChange`, `git.openFile` and any name starting with `$scm:`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for the legacy provider methods
//!   (`$scm:createSourceControl`, `$scm:updateSourceControl`,
//!   `$scm:updateGroup`, `$scm:registerInputBox`), the main-thread SCM methods
//!   (`$scm:registerSourceControl`, `$scm:unregisterSourceControl`,
//!   `$scm:registerGroups`, `$scm:updateGroupLabel`, `$scm:unregisterGroup`,
//!   `$scm:spliceResourceStates`, `$scm:setInputBox*`,
//!   `$scm:setValidationProviderIsEnabled`, `$scm:showValidationMessage`,
//!   `$scm:onDidChangeHistoryProvider*`, `$scm:onDidChangeArtifacts`), the
//!   workbench callback methods (`$scm:onInputBoxValueChange`,
//!   `$scm:setSelectedSourceControl`, `$scm:executeResourceCommand`), the
//!   quick-diff methods (`$scm:registerQuickDiffProvider`,
//!   `$scm:unregisterQuickDiffProvider`,
//!   `$scm:createSourceControlDiffInformation`,
//!   `$scm:disposeSourceControlDiffInformation`) and the diff aliases
//!   `vscode.diff`, `$scm:openDiff`, `git.openChange` and `git.openFile`.
//! - The main-thread methods round-trip through `sky://scm/register`,
//!   `sky://scm/unregister` or `sky://scm/command` via
//!   `SendUserInterfaceRequest`; the diff aliases MUST forward the parameters
//!   to `sky://editor/diff` and return `null` when the request fails.
//! - `$scm:setInputBoxValue` / `$scm:setInputBoxPlaceholder` also persist the
//!   value/placeholder on the Mountain provider through `StoreInputBoxValue` /
//!   `StoreInputBoxPlaceholder` before forwarding to Sky, so
//!   `GetSourceControls` reflects extension writes without emitting
//!   `SCMProviderChanged` (which would reset Sky's SCM input model).
//! - `$scm:setInputBoxEnablement` / `$scm:setInputBoxVisibility` also persist
//!   the `Enabled` / `Visible` flags on the Mountain provider through
//!   `StoreInputBoxEnablement` / `StoreInputBoxVisibility` before forwarding to
//!   Sky's `sky://scm/command` (`setInputBoxEnablement` /
//!   `setInputBoxVisibility`), with the same no-`SCMProviderChanged` rule.
//! - `$scm:onInputBoxValueChange` calls
//!   `SourceControlManagementProvider::OnInputBoxValueChange` (state machine
//!   `InputBoxIdle -> ValueChanged -> Notified`);
//!   `$scm:setSelectedSourceControl` calls `SetSelectedSourceControl`
//!   (`SelectedProvider -> Selected -> Notified`);
//!   `$scm:executeResourceCommand` calls `ExecuteResourceCommand` (`Requested
//!   -> Dispatched -> Replied`). Payloads accept named object fields (`handle`,
//!   `value`, `groupHandle`, `resourceHandle`, `preserveFocus`) and positional
//!   arrays.
//! - Refuses any other method with `Matches == false` and `CreateEffect ==
//!   None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Other `$scm:*` names match `Matches` but have no `CreateEffect` arm and
//!   return `None`.
//! - `$scm:updateSourceControl` persists
//!   count/commitTemplate/acceptInputCommand through the provider trait but the
//!   remaining `SCMProviderFeatures` (contextValue, actionButton,
//!   statusBarCommands, quick-diff/history/artifact flags) only travel to Sky;
//!   they are not retained for replay.
//! - Quick-diff, history-provider and artifact-provider data callbacks to the
//!   extension host (`$provideOriginalResource`, `$provideHistoryItems`,
//!   `$provideArtifacts`, `$validateInput`) are not invoked from here; Sky's
//!   SCM shim calls them through Cocoon's `cocoon:request` reverse routes
//!   (`scm.provideOriginalResource`, `scm.provideHistoryItems`,
//!   `scm.provideArtifacts`, `scm.validateInput`).
//! - The workbench callback arms do not validate provider/group/resource
//!   handles before dispatching: the ext host answers `undefined` for an
//!   unknown source control or group, and the helpers log unknown providers.

/// Returns `true` when `MethodName` is `vscode.diff`, `$scm:openDiff`,
/// `git.openChange`, `git.openFile` or starts with `$scm:`.
pub fn Matches(MethodName:&str) -> bool {
	MethodName == "git.openChange"
		|| MethodName == "git.openFile"
		|| crate::EffectClaims::Matches("SCM", MethodName)
}

use std::sync::Arc;

use Common::{Environment::Requires::Trait as _, SourceControlManagement};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			BoolAt,
			I64At,
			StringAt,
			ValAt,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Rebuilds a URL string from a VS Code `URIComponents` JSON object, a bare
/// string, or an `{ external }` / `{ path }` object. Falls back to `file:///`.
fn RootURIString(Raw:&Value) -> String {
	match Raw {
		Value::String(Text) if !Text.is_empty() => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object.get("external").and_then(Value::as_str) {
				return Text.to_string();
			}

			if let Some(Text) = Object.get("path").and_then(Value::as_str) {
				if Text.starts_with('/') {
					return format!("file://{}", Text);
				}
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("");

			if !Scheme.is_empty() {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut URL = format!("{}://{}{}", Scheme, Authority, Path);

				if !Query.is_empty() {
					URL.push('?');

					URL.push_str(Query);
				}

				if !Fragment.is_empty() {
					URL.push('#');

					URL.push_str(Fragment);
				}

				return URL;
			}

			"file:///".to_string()
		},

		_ => "file:///".to_string(),
	}
}

/// Reads a numeric handle from an object field or a positional slot.
fn HandleParamOf(Parameters:&Value, Key:&str, Index:usize) -> u32 {
	Parameters
		.get(Key)
		.and_then(Value::as_u64)
		.map(|Handle| Handle as u32)
		.unwrap_or_else(|| I64At(Parameters, Index) as u32)
}

/// Reads a string value from an object field or a positional slot.
fn StringParamOf(Parameters:&Value, Key:&str, Index:usize) -> String {
	Parameters
		.get(Key)
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, Index))
}

/// Reads an optional numeric handle (`null`/absent clears the selection).
fn OptionalHandleParamOf(
	Parameters:&Value,

	Key:&str,

	Index:usize,
) -> Option<u32> {
	if let Some(Field) = Parameters.get(Key) {
		return match Field {
			Value::Null => None,

			Value::Number(Number) => {
				Number.as_u64().map(|Handle| Handle as u32)
			},

			_ => None,
		};
	}

	if Parameters.is_array() {
		return match Parameters.get(Index) {
			Some(Value::Number(Number)) => {
				Number.as_u64().map(|Handle| Handle as u32)
			},

			_ => None,
		};
	}

	None
}

/// Reads a boolean flag from an object field or a positional slot.
fn BoolParamOf(Parameters:&Value, Key:&str, Index:usize) -> bool {
	Parameters
		.get(Key)
		.and_then(Value::as_bool)
		.unwrap_or_else(|| BoolAt(Parameters, Index))
}

/// Sends one SCM UI request and returns its reply, falling back to `null` when
/// Sky does not answer.
async fn SkyRequest(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Channel:&str,

	Payload:Value,
) -> Value {
	match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
		Environment,
		Channel,
		Payload,
	)
	.await
	{
		Ok(Result) => Result,

		Err(Error) => {
			dev_log!(
				"scm",
				"warn: [SCM] {} did not answer ({:?}); returning null",
				Channel,
				Error
			);

			Value::Null
		},
	}
}

/// Sends one `sky://scm/command` UI request for an operation without a
/// dedicated channel.
async fn Command(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Operation:&str,

	Fields:Value,
) -> Value {
	let mut Payload = match Fields {
		Value::Object(Object) => Value::Object(Object),

		_ => json!({}),
	};

	if let Value::Object(Object) = &mut Payload {
		Object.insert("op".to_string(), json!(Operation));
	}

	match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
		Environment,
		"sky://scm/command",
		Payload,
	)
	.await
	{
		Ok(Result) => Result,

		Err(Error) => {
			dev_log!(
				"scm",
				"warn: [SCM] sky://scm/command did not answer ({:?}); \
				 returning null",
				Error
			);

			Value::Null
		},
	}
}

/// Builds the source-control effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when a legacy source-control provider
/// call fails; the diff and main-thread arms log and return `null` on a failed
/// request.
pub fn CreateEffect<R:Runtime>(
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
					let _ = provider
						.UpdateSourceControl(Handle, Update.clone())
						.await;
				}

				let Result = Command(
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

					let Result = Command(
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

				let RootURIStr = RootURIString(&RootURI);

				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				let _ = provider
					.CreateSourceControl(json!({
						"handle": Handle,
						"id": ID,
						"label": Label,
						"rootUri": RootURIStr,
					}))
					.await;

				let Result = SkyRequest(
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
						"scmId": ID,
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

				let _ = provider.DisposeSourceControl(Handle).await;

				let Result = SkyRequest(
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

				let Result = Command(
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

				let Result = Command(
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

				let Result = Command(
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

				let Result = Command(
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
				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxValue(
						&run_time.Environment,

						Handle,

						Value_.clone(),
					);

				let Result = Command(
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

				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxPlaceholder(
						&run_time.Environment,

						Handle,

						Placeholder.clone(),
					);

				let Result = Command(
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

				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxEnablement(
						&run_time.Environment,

						Handle,

						Enabled,
					);

				let Result = Command(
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

				let _ =
					crate::Environment::SourceControlManagementProvider::StoreInputBoxVisibility(
						&run_time.Environment,

						Handle,

						Visible,
					);

				let Result = Command(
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

				let Result = Command(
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

				let Result = Command(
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
				let Handle = HandleParamOf(&Parameters, "handle", 0);

				let Value_ = StringParamOf(&Parameters, "value", 1);

				let Result =
					crate::Environment::SourceControlManagementProvider::OnInputBoxValueChange(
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
				let Handle = OptionalHandleParamOf(&Parameters, "handle", 0);

				let Result =
					crate::Environment::SourceControlManagementProvider::SetSelectedSourceControl(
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
				let Handle = HandleParamOf(&Parameters, "handle", 0);

				let GroupHandle = HandleParamOf(&Parameters, "groupHandle", 1);

				let ResourceHandle =
					HandleParamOf(&Parameters, "resourceHandle", 2);

				let PreserveFocus =
					BoolParamOf(&Parameters, "preserveFocus", 3);

				let Result =
					crate::Environment::SourceControlManagementProvider::ExecuteResourceCommand(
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

				let Result = Command(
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

				let Result = Command(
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

				let Result = Command(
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

				let Result = Command(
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

				let Result = Command(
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
				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors
					.DiffInformation
					.Insert(
						format!("quickDiff:{}", Handle),
						json!({
							"handle": Handle,
							"includeChatEdits": IncludeChatEdits.clone(),
							"uri": URI.clone(),
						}),
					);

				let Result = Command(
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

				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors
					.DiffInformation
					.Remove(&format!("quickDiff:{}", Handle));

				let Result = Command(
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

				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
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

						Store::Discard::Ack(Store::Discard::Reason::New("Effect:SCM"))
					},
				}
			})
		},

		_ => None,
	}
}
