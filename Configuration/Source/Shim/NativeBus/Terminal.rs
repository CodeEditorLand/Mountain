//! # LibraryMountain::Shim::NativeBus::Terminal: terminal handlers
//!
//! ## Contract
//!
//! - `Fn(app_handle, method, params) -> Result<Value, String>`: handles
//!   `terminal:write` and `terminal:resize` against the runtime terminal
//!   provider.
//!
//! ## Limits
//!
//! - Returns `Err` for an unknown terminal method, a missing id, or a failed
//!   write; resize failures are logged and swallowed.

/// Handles `terminal:write` and `terminal:resize` against the runtime
/// terminal provider.
///
/// # Errors
///
/// Returns `Err` for an unknown terminal method, a missing id, or a failed
/// write; resize failures are logged and swallowed.
pub(super) async fn Fn(
	app_handle:&AppHandle,

	method:&str,

	params:&Value,
) -> Result<Value, String> {

	match method {
		"terminal:write" => {
			let pty_id = M!(params |> Key("id") |> Numbered)
				.ok_or("terminal:write missing id")?;

			let data = M!(params |> Key("data") |> Texted |> Or(""));

			dev_log!(
				"nativebus",

				"terminal:write id={} len={}",

				pty_id,

				data.len()
			);

			let runtime:Arc<ApplicationRunTime> =
				app_handle.state::<Arc<ApplicationRunTime>>().inner().clone();

			M!(runtime
				.Environment
				.SendTextToTerminal(pty_id, data.to_string())
				.await
				|> Text)?;

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Shim:NativeBus",
				),
			)
		},

		"terminal:resize" => {
			let pty_id = M!(params |> Key("id") |> Numbered)
				.ok_or("terminal:resize missing id")?;

			let cols = M!(params |> Key("cols") |> Numbered |> Or(80)) as u16;

			let rows = M!(params |> Key("rows") |> Numbered |> Or(24)) as u16;

			// Clamp to ≥ 1 - portable-pty crashes on 0x0
			let cols = if cols == 0 { 1 } else { cols };

			let rows = if rows == 0 { 1 } else { rows };

			dev_log!(
				"nativebus",

				"terminal:resize id={} {}x{}",

				pty_id,

				cols,

				rows
			);

			// Resize on a disposed terminal is a common race; log and swallow
			match {
				let Eliminated:Arc<ApplicationRunTime> = app_handle
					.state::<Arc<ApplicationRunTime>>()
					.inner()
					.clone();

				Eliminated
			}
			.Environment
			.ResizeTerminal(pty_id, cols, rows)
			.await
			{
				Err(e) => {
					dev_log!(
						"nativebus",

						"terminal:resize failed for id={}: {}",

						pty_id,

						e
					);
				},

				Ok(_) => {},
			}

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Shim:NativeBus",
				),
			)
		},

		_ => Err(format!("NativeBus: unknown terminal method {}", method)),
	}
}

use std::sync::Arc;

use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
