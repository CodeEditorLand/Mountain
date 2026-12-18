//! # Mountain::RPC::CocoonService::GenericNotification::Dispatcher
//!
//! ## What this is
//!
//! Dispatcher for the legacy `send_mountain_notification` gRPC endpoint:
//! `register_*` names route through `LanguageProviders::Dispatch`, 18
//! fire-and-forget Sky emits resolve via the `SkyEmitHandlers` table, and the
//! async arms handle `registerCommand`/`unregisterCommand`, `storeSecret`/
//! `deleteSecret` and `writeFile`.
//!
//! ## What it refuses
//!
//! - Unknown methods: logged; empty or unparseable params become `Value::Null`;
//!   always returns `Empty`.
use std::collections::HashMap;

use once_cell::sync::Lazy;
use serde_json::Value;
use tonic::{Request, Response, Status};
use ::Vine::Generated::{Empty, GenericNotification as GenericNotificationMsg};

use super::{Commands, LanguageProviders, SkyEmit};
use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

type SkyEmitHandler = fn(Value, &MountainEnvironment);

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
			("output.dispose", SkyEmit::OutputDispose::Fn as SkyEmitHandler),
			(
				"set_language_configuration",
				SkyEmit::SetLanguageConfiguration::Fn as SkyEmitHandler,
			),
		])
	});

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

	// ---- Language Providers (APIFactoryService.ts register_*_provider
	// strings) ----
	if Method.starts_with("register_") {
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
			Handler(Params, &Service.environment);

			return Ok(Response::new(Empty {}));
		},

		None => {},
	}

	match Method {
		// ---- Commands ----
		Store::Vocabulary::Mechanism::Register_Command => {
			Commands::RegisterCommand::Fn(Params, &Service.environment).await;
		},

		"unregisterCommand" => {
			Commands::UnregisterCommand::Fn(Params, &Service.environment).await;
		},

		// ---- Secrets (fire-and-forget variants) ----
		"storeSecret" => {
			use CommonLibrary::{Secret, Secret::Provider::Trait as _};

			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let Value = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

			let _ =
				Service.environment.StoreSecret(ExtensionID, Key, Value).await;
		},

		"deleteSecret" => {
			use CommonLibrary::{Secret, Secret::Provider::Trait as _};

			let ExtensionID =
				M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

			let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

			let _ = Service.environment.DeleteSecret(ExtensionID, Key).await;
		},

		// ---- File system (fire-and-forget write) ----
		"writeFile" => {
			let URI = M!(
				Params
					|> Key("uri")
					|> Map(|V| V
						.get("value")
						.and_then(|W| W.as_str())
						.or_else(|| V.as_str())
						.unwrap_or("")
						.replace("file://", ""))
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
