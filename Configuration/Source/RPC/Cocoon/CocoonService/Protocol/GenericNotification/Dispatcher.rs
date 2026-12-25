//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Dispatcher: route notifications
//!
//! ## Contract
//!
//! - `Fn(Service, Request<GenericNotificationMsg>) -> Result<Response<Empty>,
//!   Status>`: routes a generic `send_mountain_notification` method: the SCM
//!   methods `register_scm_provider`, `register_scm_resource_group`,
//!   `update_scm_group` and `unregister_scm_provider` go to the `SCM` handlers
//!   before the generic provider branch; `register_*` and `unregister_*` names,
//!   plus the camelCase and `MainThread*Shape`-qualified decoration /
//!   text-document-content boundary spellings, go to
//!   `LanguageProviders::Dispatch::Fn`; the `SkyEmitHandlers` table resolves
//!   the dotted and legacy aliases (including `output.reveal` and
//!   `outputChannel.hide`) to sky-emit handlers; `statusBar.*`, `debug.*`,
//!   `webview.*` and `tests.*` families resolve by prefix to
//!   `StatusBarLifecycle`, `DebugLifecycle`, `WebviewLifecycle` and
//!   `TestsLifecycle`; `terminal.resize` delegates to the terminal resize
//!   handler; the remaining arms handle `registerCommand`, `unregisterCommand`,
//!   `storeSecret`, `deleteSecret` and `writeFile`.
//! - `MUST` route the SCM methods through the `SCM` handlers and route the
//!   provider notifications matched by `IsLanguageProviderNotification` through
//!   `LanguageProviders::Dispatch::Fn`, returning `Empty` without falling
//!   through.
//! - `MUST` parse an empty or invalid JSON `parameter` as `Value::Null`
//!   (mechanism: `from_slice(...).unwrap_or(Value::Null)`).
//! - Under `ReactorOutput`, the eight output-channel handlers are `async fn`
//!   and awaited through `SkyEmitHandlers::DispatchOutputAsync` after the
//!   synchronous table lookup misses; the default build keeps them in the sync
//!   table.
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
//! - Does not propagate SCM handler failures: each SCM handler logs and returns
//!   `()`.
//! - Does not emit a channel for an unknown `statusBar.*`, `debug.*`,
//!   `webview.*` or `tests.*` suffix: the family handlers log and ignore it.
//!
//! Implementation detail: `SkyEmitHandler`, `SkyEmitHandlers` and
//! `IsLanguageProviderNotification` are used by `Fn` alone, so they live in
//! child modules beside it.

mod IsLanguageProviderNotification;

mod SkyEmitHandlers;

mod SkyEmitHandler;

/// Routes one generic notification to its handler and returns `Empty`.
///
/// # Errors
///
/// Never returns `Err`: all handler failures are discarded or logged.
pub async fn Fn(
	Service:&Struct,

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
			SCM::UnregisterSCMProvider::Fn(Params, &Service.Environment).await;

			return Ok(Response::new(Empty {}));
		},

		_ => {},
	}

	// ---- Legacy dotted aliases with existing handlers ----
	if Method == "terminal.resize" {
		TerminalResize::Fn(Service, &Params).await;

		return Ok(Response::new(Empty {}));
	}

	// Under `ReactorTasks`, registering a task provider awaits a typed task
	// registry command, so it is handled here instead of the sync dispatch.
	#[cfg(feature = "ReactorTasks")]
	if Method == "register_task_provider" {
		LanguageProviders::Dispatch::RegisterTaskProvider(Params, Service)
			.await;

		return Ok(Response::new(Empty {}));
	}

	// ---- Language Providers (register_*/unregister_* and boundary aliases)
	// ----
	if IsLanguageProviderNotification::Fn(Method) {
		if !LanguageProviders::Dispatch::Fn(Method, Params, Service) {
			dev_log!(
				"cocoon",
				"[CocoonService] Unknown notification method: '{}'",
				notification.method
			);
		}

		return Ok(Response::new(Empty {}));
	}

	// Under `ReactorTasks` the task-completion handler is `async fn`, so it is
	// absent from the sync table above and awaited here instead.
	#[cfg(feature = "ReactorTasks")]
	if Method == "task.completed" || Method == "tasks.completed" {
		SkyEmit::TaskCompleted::Fn(Params, &Service.Environment).await;

		return Ok(Response::new(Empty {}));
	}

	// ---- Fire-and-forget Sky emits (webview, status bar, output, progress,
	// openExternal, language configuration) ----
	match SkyEmitHandlers::Const.get(Method) {
		Some(Handler) => {
			Handler(Params, &Service.Environment);

			return Ok(Response::new(Empty {}));
		},

		None => {},
	}

	// Under `ReactorOutput` the output handlers are `async fn`, so they are
	// absent from the sync table above and awaited here instead.
	#[cfg(feature = "ReactorOutput")]
	if SkyEmitHandlers::DispatchOutputAsync(
		Method,
		&Params,
		&Service.Environment,
	)
	.await
	{
		return Ok(Response::new(Empty {}));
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
		Store::Foundation::Vocabulary::Mechanism::Register_Command => {
			Commands::RegisterCommand::Fn(Params, &Service.Environment).await;
		},

		"unregisterCommand" => {
			Commands::UnregisterCommand::Fn(Params, &Service.Environment).await;
		},

		// ---- Secrets (fire-and-forget variants) ----
		"storeSecret" => {
			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let Value = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

			let _ =
				Service.Environment.StoreSecret(ExtensionID, Key, Value).await;

			use Common::{Secret, Secret::Provider::Trait as _};
		},

		"deleteSecret" => {
			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let _ = Service.Environment.DeleteSecret(ExtensionID, Key).await;

			use Common::{Secret, Secret::Provider::Trait as _};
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

						crate::VSCode::base::common::uri::URI::file::ToPath::Fn(Raw)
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

use serde_json::Value;
use tonic::{Request, Response, Status};
use Vine::Generated::{Empty, GenericNotification as GenericNotificationMsg};

use super::{Commands, LanguageProviders, SCM, SkyEmit, TerminalResize};
use crate::{RPC::CocoonService::Struct, dev_log};
