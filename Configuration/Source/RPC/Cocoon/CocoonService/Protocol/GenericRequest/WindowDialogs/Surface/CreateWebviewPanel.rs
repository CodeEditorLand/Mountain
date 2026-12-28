//! # WindowDialogs::Surface::CreateWebviewPanel: create a webview panel
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://webview/create` with `{extension, handle, iconPath, options,
//!   preserveFocus, title, viewColumn, viewType}` and replies `{ "handle":
//!   <Handle> }`.
//! - `MUST` reuse a supplied non-empty string or numeric `handle` and only mint
//!   the millisecond handle when the caller supplied none (mechanism: `Value`
//!   match before the clock read).
//! - `MUST` accept the MainThread positional shape `[extension, handle,
//!   viewType, initData, showOptions]`, reading `initData.title`,
//!   `initData.webviewOptions` and `showOptions.viewColumn`/`preserveFocus`,
//!   and the object shape `{extension, handle, iconPath, options,
//!   preserveFocus, title, viewColumn, viewType}` (mechanism: `match` on
//!   `Params`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"webview.createPanel: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - The minted fallback `handle` is the current Unix time in milliseconds; two
//!   panels created in the same millisecond receive the same handle.
//! - The minted fallback falls back to `0` when the clock precedes the epoch.
//! - Missing `viewType` or `title` defaults to `""`; missing `preserveFocus`
//!   defaults to `false` (mechanism: `Or`).
//! - A missing `viewColumn` is sent as JSON `null`.
//! - Does not validate `options`; a missing value is sent as `{}`.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emit `sky://webview/create` and return the time-based handle.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Positional = Params.is_array();

	let ViewType =
		super::super::super::Parameters::Text::Fn(&Params, "viewType", 2);

	let Title = match Positional {
		true => {
			super::super::super::Parameters::At::Fn(&Params, "title", 3)
				.and_then(|Init| Init.get("title"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		false => super::super::super::Parameters::Text::Fn(&Params, "title", 3),
	};

	// Stock VS Code's `$createWebviewPanel` already minted the handle and sends
	// it with the request; reuse it so the reply and the Sky panel registry
	// agree. Older callers omit it and get the historical millisecond handle.
	let Handle =
		match super::super::super::Parameters::At::Fn(&Params, "handle", 1) {
			Some(Value::String(Text)) if !Text.is_empty() => {
				Value::String(Text.clone())
			},

			Some(Value::Number(Number)) => Value::Number(Number.clone()),

			_ => {
				let Minted = M!(
					std::time::SystemTime::now()
						|> Since(std::time::UNIX_EPOCH)
						|> Ok
						|> Map(|D| D.as_millis() as u64)
						|> Default
				);

				Value::Number(Minted.into())
			},
		};

	let PreserveFocus = match Positional {
		true => {
			super::super::super::Parameters::At::Fn(&Params, "preserveFocus", 4)
				.and_then(|Options| Options.get("preserveFocus"))
				.and_then(Value::as_bool)
				.unwrap_or(false)
		},

		false => {
			super::super::super::Parameters::Flag::Fn(
				&Params,

				"preserveFocus",

				0,
			)
		},
	};

	let ViewColumn = match Positional {
		true => {
			super::super::super::Parameters::At::Fn(&Params, "viewColumn", 4)
				.and_then(|Options| Options.get("viewColumn"))
				.cloned()
		},

		false => Params.get("viewColumn").cloned(),
	};

	let Extension = match Positional {
		true => {
			super::super::super::Parameters::At::Fn(&Params, "extension", 0)
				.cloned()
				.unwrap_or(Value::Null)
		},

		false => Params.get("extension").cloned().unwrap_or(Value::Null),
	};

	let Options = match Positional {
		true => {
			super::super::super::Parameters::At::Fn(&Params, "options", 3)
				.and_then(|Init| {
					Init.get("webviewOptions").or_else(|| Init.get("options"))
				})
				.cloned()
				.unwrap_or(Value::Null)
		},

		false => Params.get("options").cloned().unwrap_or(Value::Null),
	};

	match crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,

		"sky://webview/create",

		json!({
				"extension": Extension,
				"handle": Handle,
				"iconPath": (match Positional {
			true => Value::Null,

			false => Params.get("iconPath").cloned().unwrap_or(Value::Null),
		}),
				"options": Options,
				"preserveFocus": PreserveFocus,
				"title": Title,
				"viewColumn": ViewColumn,
				"viewType": ViewType,
			}),
	) {
		Ok(()) => {
			super::super::super::FileSystem::Ok::Fn(
				RequestID,

				&json!({ "handle": Handle }),
			)
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				format!("webview.createPanel: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
