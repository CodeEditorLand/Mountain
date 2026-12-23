//! # LibraryMountain::RPC::CocoonService::GenericNotification::Dispatcher: route notifications
//!
//! ## Contract
//!
//! - `Fn(Service, Request<GenericNotificationMsg>) -> Result<Response<Empty>,
//!   Status>`: routes a legacy `send_mountain_notification` method: the SCM
//!   methods `register_scm_provider`, `register_scm_resource_group`,
//!   `update_scm_group` and `unregister_scm_provider` go to the `SCM`
//!   handlers before the generic provider branch; `register_*` and
//!   `unregister_*` names, plus the camelCase and `MainThread*Shape`-qualified
//!   decoration / text-document-content boundary spellings, go to
//!   `LanguageProviders::Dispatch::Fn`; the `SkyEmitHandlers` table resolves
//!   the dotted and legacy aliases (including `output.reveal` and
//!   `outputChannel.hide`) to sky-emit handlers; `statusBar.*`, `debug.*`,
//!   `webview.*` and `tests.*` families resolve by prefix to
//!   `StatusBarLifecycle`, `DebugLifecycle`, `WebviewLifecycle` and
//!   `TestsLifecycle`; `terminal.resize` delegates to the terminal resize
//!   handler; the remaining arms handle `registerCommand`,
//!   `unregisterCommand`, `storeSecret`, `deleteSecret` and `writeFile`.
//! - `MUST` route the SCM methods through the `SCM` handlers and route the
//!   provider notifications matched by `IsLanguageProviderNotification`
//!   through `LanguageProviders::Dispatch::Fn`, returning `Empty` without
//!   falling through.
//! - `MUST` parse an empty or invalid JSON `parameter` as `Value::Null`
//!   (mechanism: `from_slice(...).unwrap_or(Value::Null)`).
//! - `MUST` return `Ok(Empty)` on every path; unknown methods are logged and
//!   ignored.
//!
//! ## Limits
//!
//! - Does not propagate handler failures: command, secret and file-write
//!   results are discarded or logged.
//! - Does not validate `writeFile` paths or decode percent-encoded URIs: it
//!   strips `file://` and writes the remaining path directly.
//! - Does not accept base64 text for `writeFile` content: only a JSON byte
//!   array is decoded, and a missing or invalid value becomes empty.
//! - Does not report malformed parameter JSON as an error.
//! - Does not propagate SCM handler failures: each SCM handler logs and
//!   returns `()`.
//! - Does not emit a channel for an unknown `statusBar.*`, `debug.*`,
//!   `webview.*` or `tests.*` suffix: the family handlers log and ignore it.
//!
//! Implementation detail: `SkyEmitHandler` and `SkyEmitHandlers` are used by
//! `Fn` alone, so they live here rather than at their own addresses.
use std::collections::HashMap;

use once_cell::sync::Lazy;
use serde_json::Value;
use tonic::{Request, Response, Status};
use Vine::Generated::{Empty, GenericNotification as GenericNotificationMsg};

use super::{Commands, LanguageProviders, SCM, SkyEmit, TerminalResize};
use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Signature of a fire-and-forget Sky-emit handler.
type SkyEmitHandler = fn(Value, &MountainEnvironment);

/// Returns whether `Method` is handled by
/// `LanguageProviders::Dispatch::Fn`: every `register_*` / `unregister_*`
/// provider spelling, plus the camelCase and `MainThread*Shape`-qualified
/// decoration and text-document-content boundary methods.
fn IsLanguageProviderNotification(Method:&str) -> bool {
	if Method.starts_with("register_") || Method.starts_with("unregister_") {
		return true;
	}

	matches!(
		Method,
		"registerDecorationProvider"
			| "registerFileDecorationProvider"
			| "unregisterDecorationProvider"
			| "unregisterFileDecorationProvider"
			| "registerTextContentProvider"
			| "registerTextDocumentContentProvider"
			| "unregisterTextContentProvider"
			| "unregisterTextDocumentContentProvider"
			| "MainThreadDecorationsShape.registerDecorationProvider"
			| "MainThreadDecorationsShape.unregisterDecorationProvider"
			| "MainThreadDocumentContentProvidersShape.registerTextContentProvider"
			| "MainThreadDocumentContentProvidersShape.unregisterTextContentProvider"
	)
}

/// Maps notification method names to their Sky-emit handler functions.
static SkyEmitHandlers:Lazy<HashMap<&'static str, SkyEmitHandler>> =
	Lazy::new(|| {
		HashMap::from([
			(
				"onDidReceiveMessage",
				SkyEmit::OnDidReceiveMessage::Fn as SkyEmitHandler,
			),
			(
				"webview.postMessage",
				SkyEmit::WebviewPostMessage::Fn as SkyEmitHandler,
			),
			("webview.dispose", SkyEmit::WebviewDispose::Fn as SkyEmitHandler),
			("progress.start", SkyEmit::ProgressStart::Fn as SkyEmitHandler),
			("progress.update", SkyEmit::ProgressUpdate::Fn as SkyEmitHandler),
			(
				"progress.complete",
				SkyEmit::ProgressComplete::Fn as SkyEmitHandler,
			),
			("openExternal", SkyEmit::OpenExternal::Fn as SkyEmitHandler),
			(
				"setStatusBarText",
				SkyEmit::SetStatusBarText::Fn as SkyEmitHandler,
			),
			(
				"statusBar.setText",
				SkyEmit::SetStatusBarText::Fn as SkyEmitHandler,
			),
			(
				"disposeStatusBarItem",
				SkyEmit::DisposeStatusBarItem::Fn as SkyEmitHandler,
			),
			(
				"statusBar.dispose",
				SkyEmit::DisposeStatusBarItem::Fn as SkyEmitHandler,
			),
			("output.create", SkyEmit::OutputCreate::Fn as SkyEmitHandler),
			("output.append", SkyEmit::OutputAppend::Fn as SkyEmitHandler),
			(
				"output.appendLine",
				SkyEmit::OutputAppendLine::Fn as SkyEmitHandler,
			),
			("output.clear", SkyEmit::OutputClear::Fn as SkyEmitHandler),
			("output.show", SkyEmit::OutputShow::Fn as SkyEmitHandler),
			("output.reveal", SkyEmit::OutputShow::Fn as SkyEmitHandler),
			("output.dispose", SkyEmit::OutputDispose::Fn as SkyEmitHandler),
			(
				"set_language_configuration",
				SkyEmit::SetLanguageConfiguration::Fn as SkyEmitHandler,
			),
			("tree.refresh", SkyEmit::TreeRefresh::Fn as SkyEmitHandler),
			("markers.change", SkyEmit::MarkersChange::Fn as SkyEmitHandler),
			(
				"language.markers.change",
				SkyEmit::MarkersChange::Fn as SkyEmitHandler,
			),
			(
				"window.showMessage",
				SkyEmit::WindowShowMessage::Fn as SkyEmitHandler,
			),
			("task.completed", SkyEmit::TaskCompleted::Fn as SkyEmitHandler),
			("tasks.completed", SkyEmit::TaskCompleted::Fn as SkyEmitHandler),
			(
				"languageClient.status",
				SkyEmit::LanguageServerStatus::Fn as SkyEmitHandler,
			),
			(
				"languageServer.status",
				SkyEmit::LanguageServerStatus::Fn as SkyEmitHandler,
			),
			(
				"security.incident",
				SkyEmit::SecurityIncident::Fn as SkyEmitHandler,
			),
			("output.replace", SkyEmit::OutputReplace::Fn as SkyEmitHandler),
			(
				"outputChannel.create",
				SkyEmit::OutputCreate::Fn as SkyEmitHandler,
			),
			(
				"outputChannel.append",
				SkyEmit::OutputAppend::Fn as SkyEmitHandler,
			),
			(
				"outputChannel.appendLine",
				SkyEmit::OutputAppendLine::Fn as SkyEmitHandler,
			),
			(
				"outputChannel.clear",
				SkyEmit::OutputClear::Fn as SkyEmitHandler,
			),
			(
				"outputChannel.replace",
				SkyEmit::OutputReplace::Fn as SkyEmitHandler,
			),
			(
				"outputChannel.show",
				SkyEmit::OutputShow::Fn as SkyEmitHandler,
			),
			(
				"outputChannel.hide",
				SkyEmit::OutputHide::Fn as SkyEmitHandler,
			),
			(
				"outputChannel.dispose",
				SkyEmit::OutputDispose::Fn as SkyEmitHandler,
			),
			(
				"statusBar.message",
				SkyEmit::StatusBarMessage::Fn as SkyEmitHandler,
			),
			(
				"progress.report",
				SkyEmit::ProgressReport::Fn as SkyEmitHandler,
			),
			("progress.end", SkyEmit::ProgressEnd::Fn as SkyEmitHandler),
		])
	});

/// Routes one legacy generic notification to its handler and returns `Empty`.
///
/// # Errors
///
/// Never returns `Err`: all handler failures are discarded or logged.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	request:Request<GenericNotificationMsg>,
) -> Result<Response<Empty>, Status> {
	let notification = request.into_inner();

	dev_log!(
		"cocoon",
		"[CocoonService] Notification router: method='{}'",
		notification.method
	);

	// Deserialise notification parameters as JSON
	let Params:Value = if notification.parameter.is_empty() {
		Value::Null
	} else {
		serde_json::from_slice(&notification.parameter).unwrap_or(Value::Null)
	};

	let Method = notification.method.as_str();

	// ---- Source-control notifications ----
	// These must run before the generic `register_` branch: SCM registration
	// methods start with `register_` but are not language feature providers.
	match Method {
		"register_scm_provider" => {
			SCM::RegisterSCMProvider::Fn(Params, &Service.Environment).await;

			return Ok(Response::new(Empty {}));
		},

		"register_scm_resource_group" => {
			SCM::RegisterSCMResourceGroup::Fn(Params, &Service.Environment)
				.await;

			return Ok(Response::new(Empty {}));
		},

		"update_scm_group" => {
			SCM::UpdateSCMGroup::Fn(Params, &Service.Environment).await;

			return Ok(Response::new(Empty {}));
		},

		"unregister_scm_provider" => {
			SCM::UnregisterSCMProvider::Fn(Params, &Service.Environment)
				.await;

			return Ok(Response::new(Empty {}));
		},

		_ => {},
	}

	// ---- Legacy dotted aliases with existing handlers ----
	if Method == "terminal.resize" {
		TerminalResize::Fn(Service, &Params).await;

		return Ok(Response::new(Empty {}));
	}

	// ---- Language Providers (register_*/unregister_* and boundary aliases) ----
	if IsLanguageProviderNotification(Method) {
		if !LanguageProviders::Dispatch::Fn(Method, Params, Service) {
			dev_log!(
				"cocoon",
				"[CocoonService] Unknown notification method: '{}'",
				notification.method
			);
		}

		return Ok(Response::new(Empty {}));
	}

	// ---- Fire-and-forget Sky emits (webview, status bar, output, progress,
	// openExternal, language configuration) ----
	match SkyEmitHandlers.get(Method) {
		Some(Handler) => {
			Handler(Params, &Service.Environment);

			return Ok(Response::new(Empty {}));
		},

		None => {},
	}

	// ---- Family handlers keyed by a dotted prefix ----
	// The table above keeps the exact aliases (`statusBar.setText`,
	// `statusBar.dispose`, `webview.postMessage`, `webview.dispose`); every
	// other method in these families resolves by suffix so a new notification
	// spelling reaches the same Sky channel without a table row.
	if Method.starts_with("statusBar.") {
		SkyEmit::StatusBarLifecycle::Fn(Method, Params, &Service.Environment);

		return Ok(Response::new(Empty {}));
	}

	if Method.starts_with("debug.") {
		SkyEmit::DebugLifecycle::Fn(Method, Params, &Service.Environment);

		return Ok(Response::new(Empty {}));
	}

	if Method.starts_with("webview.") {
		SkyEmit::WebviewLifecycle::Fn(Method, Params, &Service.Environment);

		return Ok(Response::new(Empty {}));
	}

	if Method.starts_with("tests.") {
		SkyEmit::TestsLifecycle::Fn(Method, Params, &Service.Environment);

		return Ok(Response::new(Empty {}));
	}

	match Method {
		// ---- Commands ----
		Store::Vocabulary::Mechanism::Register_Command => {
			Commands::RegisterCommand::Fn(Params, &Service.Environment).await;
		},

		"unregisterCommand" => {
			Commands::UnregisterCommand::Fn(Params, &Service.Environment).await;
		},

		// ---- Secrets (fire-and-forget variants) ----
		"storeSecret" => {
			use Common::{Secret, Secret::Provider::Trait as _};

			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let Value = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

			let _ =
				Service.Environment.StoreSecret(ExtensionID, Key, Value).await;
		},

		"deleteSecret" => {
			use Common::{Secret, Secret::Provider::Trait as _};

			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let _ = Service.Environment.DeleteSecret(ExtensionID, Key).await;
		},

		// ---- File system (fire-and-forget write) ----
		"writeFile" => {
			let URI = M!(
				Params
					|> Key("uri")
					|> Map(|V| {
						let Raw = V
							.get("value")
							.and_then(|W| W.as_str())
							.or_else(|| V.as_str())
							.unwrap_or("");

						crate::IPC::URIComponents::FromFilePath::ToPath(Raw)
							.to_string_lossy()
							.into_owned()
					})
					|> Default
			);

			let Content:Vec<u8> = M!(Bytes(Params, "content"));

			let _ = tokio::fs::write(&URI, &Content).await;
		},

		_ => {
			dev_log!(
				"cocoon",
				"[CocoonService] Unknown notification method: '{}'",
				notification.method
			);
		},
	}

	Ok(Response::new(Empty {}))
}
