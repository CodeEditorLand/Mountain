//! # CreateEffectForRequest::SCM: the source-control methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `vscode.diff`, `$scm:openDiff` and any
//!   name starting with `$scm:`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for `$scm:createSourceControl`,
//!   `$scm:updateSourceControl`, `$scm:updateGroup`, `$scm:registerInputBox`
//!   and the diff aliases `vscode.diff`, `$scm:openDiff`, `git.openChange` and
//!   `git.openFile`.
//! - The diff aliases MUST forward the parameters to `sky://editor/diff` and
//!   return `null` when the request fails.
//! - Refuses any other method with `Matches == false` and `CreateEffect ==
//!   None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not claim `git.openChange` or `git.openFile` in `Matches`; those
//!   names never reach the `CreateEffect` diff arm through the dispatcher.
//! - Other `$scm:*` names match `Matches` but have no `CreateEffect` arm and
//!   return `None`.

/// Returns `true` when `MethodName` is `vscode.diff`, `$scm:openDiff` or
/// starts with `$scm:`.
pub fn Matches(MethodName:&str) -> bool {

	MethodName == "vscode.diff"
		|| MethodName == "$scm:openDiff"
		|| MethodName.starts_with("$scm:")
}

use std::sync::Arc;

use Common::{Environment::Requires::Trait as _, SourceControlManagement};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{I64At, ValAt},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the source-control effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when a source-control provider call
/// fails; the diff arm logs and returns `null` on a failed request.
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

				let handle = I64At(&Parameters, 0) as u32;

				let update = ValAt(&Parameters, 1);

				M!(provider
					.UpdateSourceControl(handle, update)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$scm:updateGroup" => {
			effect!(run_time, {
				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				let handle = I64At(&Parameters, 0) as u32;

				let group_data = ValAt(&Parameters, 1);

				M!(provider
					.UpdateSourceControlGroup(handle, group_data)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$scm:registerInputBox" => {
			effect!(run_time, {
				let provider:Arc<dyn SourceControlManagement::Provider::Trait> =
					run_time.Environment.Require();

				let handle = I64At(&Parameters, 0) as u32;

				let options = ValAt(&Parameters, 1);

				M!(provider
					.RegisterInputBox(handle, options)
					.await
					.map(|_| json!(null))
					|> Text)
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
		// `Matches` accepts only `vscode.diff`, `$scm:openDiff` and the
		// `$scm:` prefix; the two `git.*` names are not claimed by it.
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
