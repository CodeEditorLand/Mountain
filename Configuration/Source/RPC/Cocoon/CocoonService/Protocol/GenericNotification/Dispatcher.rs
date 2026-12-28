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
//! - `MUST` parse an empty, non-UTF-8, invalid or boundary-rejected JSON
//!   `parameter` as `Value::Null` through `Hosted::Boundary::Decode` (explicit
//!   typed default policy: `unwrap_or(Value::Null)`).
//! - Under `ReactorOutput`, the eight output-channel handlers are `async fn`
//!   and awaited through `SkyEmitHandlers::DispatchOutputAsync` after the
//!   synchronous table lookup misses; the default build keeps them in the sync
//!   table.
//! - Without `ReactorRPC`, `MUST` return `Ok(Empty)` on every path; unknown
//!   methods are logged and ignored.
//! - Under `ReactorRPC`, handled notifications record `Delivered` (or an
//!   explicit `Degraded` for state-changing command and SCM handlers whose
//!   signature cannot report failure), unknown methods record a bounded
//!   `Unknown`/`Gap` degradation and still acknowledge `Ok(Empty)`, and a
//!   failed `storeSecret`, `deleteSecret` or `writeFile` handler records
//!   `Failed` and returns `Err(Status)` instead of discarding the error.
//!
//! ## Limits
//!
//! - Without `ReactorRPC`, does not propagate handler failures: command, secret
//!   and file-write results are discarded or logged.
//! - `writeFile` decodes `file:` URIs and delegates to
//!   `Environment::WriteFile`, honouring `create`/`overwrite` (both default
//!   `true`); non-`file` schemes are not bridged on this fire-and-forget path.
//! - Does not accept base64 text for `writeFile` content: only a JSON byte
//!   array is decoded, and a missing or invalid value becomes empty.
//! - Does not report malformed or boundary-rejected parameter JSON as an error;
//!   it keeps the explicit `Value::Null` default.
//! - Does not propagate SCM handler failures: each SCM handler logs and returns
//!   `()`.
//! - Does not emit a channel for an unknown `statusBar.*`, `debug.*`,
//!   `webview.*` or `tests.*` suffix: the family handlers log and ignore it.
//! - Without `ReactorRPC`, handler failures remain discarded or logged and
//!   unknown methods stay silent `Ok(Empty)` acknowledgements.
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
/// Without `ReactorRPC` never returns `Err`: all handler failures are
/// discarded or logged. Under `ReactorRPC`, a failed `storeSecret`,
/// `deleteSecret` or `writeFile` returns `Err(Status)` after recording the
/// failed outcome; unknown methods still acknowledge `Ok(Empty)`.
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

	// Deserialise notification parameters through the shared boundary runtime;
	// empty, non-UTF-8, malformed or boundary-rejected payloads keep the
	// explicit typed default `Value::Null`.
	let Params:Value = if notification.parameter.is_empty() {
		Value::Null
	} else {
		let Limit = Hosted::Boundary::Limit::Default::Fn();

		std::str::from_utf8(&notification.parameter)
			.ok()
			.and_then(|Text| Hosted::Boundary::Decode::Fn(Text, &Limit).ok())
			.unwrap_or(Value::Null)
	};

	let Method = notification.method.as_str();

	// ---- Source-control notifications ----
	// These must run before the generic `register_` branch: SCM registration
	// methods start with `register_` but are not language feature providers.
	match Method {
		"register_scm_provider" => {
			SCM::RegisterSCMProvider::Fn(Params, &Service.Environment).await;

			#[cfg(feature = "ReactorRPC")]
			crate::RPC::ReactorRPC::Notification::Degraded(Method);

			return Ok(Response::new(Empty {}));
		},

		"register_scm_resource_group" => {
			SCM::RegisterSCMResourceGroup::Fn(Params, &Service.Environment)
				.await;

			#[cfg(feature = "ReactorRPC")]
			crate::RPC::ReactorRPC::Notification::Degraded(Method);

			return Ok(Response::new(Empty {}));
		},

		"update_scm_group" => {
			SCM::UpdateSCMGroup::Fn(Params, &Service.Environment).await;

			#[cfg(feature = "ReactorRPC")]
			crate::RPC::ReactorRPC::Notification::Degraded(Method);

			return Ok(Response::new(Empty {}));
		},

		"unregister_scm_provider" => {
			SCM::UnregisterSCMProvider::Fn(Params, &Service.Environment).await;

			#[cfg(feature = "ReactorRPC")]
			crate::RPC::ReactorRPC::Notification::Degraded(Method);

			return Ok(Response::new(Empty {}));
		},

		_ => {},
	}

	// ---- Legacy dotted aliases with existing handlers ----
	if Method == "terminal.resize" {
		TerminalResize::Fn(Service, &Params).await;

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	// Under `ReactorTasks`, registering a task provider awaits a typed task
	// registry command, so it is handled here instead of the sync dispatch.
	#[cfg(feature = "ReactorTasks")]
	if Method == "register_task_provider" {
		LanguageProviders::Dispatch::RegisterTaskProvider(Params, Service)
			.await;

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	// ---- Language Providers (register_*/unregister_* and boundary aliases)
	// ----
	if IsLanguageProviderNotification::Fn(Method) {
		let Handled = LanguageProviders::Dispatch::Fn(Method, Params, Service);

		if !Handled {
			dev_log!(
				"cocoon",
				"[CocoonService] Unknown notification method: '{}'",
				notification.method
			);

			#[cfg(feature = "ReactorRPC")]
			{
				return crate::RPC::ReactorRPC::Notification::Unknown(Method);
			}
		}

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	// Under `ReactorTasks` the task-completion handler is `async fn`, so it is
	// absent from the sync table above and awaited here instead.
	#[cfg(feature = "ReactorTasks")]
	if Method == "task.completed" || Method == "tasks.completed" {
		SkyEmit::TaskCompleted::Fn(Params, &Service.Environment).await;

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	// ---- Fire-and-forget Sky emits (webview, status bar, output, progress,
	// openExternal, language configuration) ----
	match SkyEmitHandlers::Const.get(Method) {
		Some(Handler) => {
			Handler(Params, &Service.Environment);

			#[cfg(feature = "ReactorRPC")]
			crate::RPC::ReactorRPC::Notification::Delivered(Method);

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
		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	// ---- Family handlers keyed by a dotted prefix ----
	// The table above keeps the exact aliases (`statusBar.setText`,
	// `statusBar.dispose`, `webview.postMessage`, `webview.dispose`); every
	// other method in these families resolves by suffix so a new notification
	// spelling reaches the same Sky channel without a table row.
	if Method.starts_with("statusBar.") {
		SkyEmit::StatusBarLifecycle::Fn(Method, Params, &Service.Environment);

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	if Method.starts_with("debug.") {
		SkyEmit::DebugLifecycle::Fn(Method, Params, &Service.Environment);

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	if Method.starts_with("webview.") {
		SkyEmit::WebviewLifecycle::Fn(Method, Params, &Service.Environment);

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	if Method.starts_with("tests.") {
		SkyEmit::TestsLifecycle::Fn(Method, Params, &Service.Environment);

		#[cfg(feature = "ReactorRPC")]
		crate::RPC::ReactorRPC::Notification::Delivered(Method);

		return Ok(Response::new(Empty {}));
	}

	match Method {
		// ---- Commands ----
		Store::Foundation::Vocabulary::Mechanism::Register_Command => {
			Commands::RegisterCommand::Fn(Params, &Service.Environment).await;

			#[cfg(feature = "ReactorRPC")]
			crate::RPC::ReactorRPC::Notification::Degraded(Method);
		},

		"unregisterCommand" => {
			Commands::UnregisterCommand::Fn(Params, &Service.Environment).await;

			#[cfg(feature = "ReactorRPC")]
			crate::RPC::ReactorRPC::Notification::Degraded(Method);
		},

		// ---- Secrets (fire-and-forget variants) ----
		"storeSecret" => {
			use Common::{Secret, Secret::Provider::Trait as _};

			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let Value = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

			let Outcome =
				Service.Environment.StoreSecret(ExtensionID, Key, Value).await;

			#[cfg(feature = "ReactorRPC")]
			{
				return crate::RPC::ReactorRPC::Notification::StateChanging(
					Method, Outcome,
				);
			}

			#[cfg(not(feature = "ReactorRPC"))]
			if let Err(Error) = Outcome {
				dev_log!(
					"cocoon",
					"warn: [CocoonService] notification '{}' failed: {}",
					Method,
					Error
				);
			}
		},

		"deleteSecret" => {
			use Common::{Secret, Secret::Provider::Trait as _};

			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let Outcome =
				Service.Environment.DeleteSecret(ExtensionID, Key).await;

			#[cfg(feature = "ReactorRPC")]
			{
				return crate::RPC::ReactorRPC::Notification::StateChanging(
					Method, Outcome,
				);
			}

			#[cfg(not(feature = "ReactorRPC"))]
			if let Err(Error) = Outcome {
				dev_log!(
					"cocoon",
					"warn: [CocoonService] notification '{}' failed: {}",
					Method,
					Error
				);
			}
		},

		// ---- File system (fire-and-forget write) ----
		"writeFile" => {
			let Raw = Params
				.get("uri")
				.and_then(|V| {
					V.get("value")
						.and_then(Value::as_str)
						.or_else(|| V.as_str())
				})
				.unwrap_or("");

			let Path =
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(Raw);

			let Create =
				crate::RPC::CocoonService::Protocol::GenericRequest::FileSystem::ProviderForward::Flag::Fn(
					&Params,

					"create",

					true,
				);

			let Overwrite =
				crate::RPC::CocoonService::Protocol::GenericRequest::FileSystem::ProviderForward::Flag::Fn(
					&Params,

					"overwrite",

					true,
				);

			let Content:Vec<u8> = M!(Bytes(Params, "content"));

			let Outcome = Service
				.Environment
				.WriteFile(&Path, Content, Create, Overwrite)
				.await;

			#[cfg(feature = "ReactorRPC")]
			{
				return crate::RPC::ReactorRPC::Notification::StateChanging(
					Method, Outcome,
				);
			}

			#[cfg(not(feature = "ReactorRPC"))]
			if let Err(Error) = Outcome {
				dev_log!(
					"cocoon",
					"warn: [CocoonService] notification '{}' failed: {}",
					Method,
					Error
				);
			}
		},

		_ => {
			dev_log!(
				"cocoon",
				"[CocoonService] Unknown notification method: '{}'",
				notification.method
			);

			#[cfg(feature = "ReactorRPC")]
			{
				return crate::RPC::ReactorRPC::Notification::Unknown(Method);
			}
		},
	}

	Ok(Response::new(Empty {}))
}

use serde_json::Value;
use tonic::{Request, Response, Status};
use Common::FileSystem::Writer::Trait as _;
use Vine::Generated::{Empty, GenericNotification as GenericNotificationMsg};

use super::{Commands, LanguageProviders, SCM, SkyEmit, TerminalResize};
use crate::{RPC::CocoonService::Struct, dev_log};
