//! # Mountain::RPC::CocoonService::Terminal::OpenTerminal: creates a terminal PTY
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: builds
//!   options JSON with `name`, `shellPath`, `shellArgs` and `cwd` (empty
//!   `shellPath` and `cwd` become `null`), calls `CreateTerminal` and returns
//!   `Empty`.
//! - Refuses a create failure with `Status::internal` prefixed `"open_terminal:
//!   "` after logging (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not return the created terminal's ID, PID or handle.
//! - Does not forward fields other than `name`, `shellPath`, `shellArgs` and
//!   `cwd`.
//! - Does not validate the name or shell path locally; `CreateTerminal` does.
use serde_json::json;
use tonic::{Response, Status};
use Common::{Terminal, Terminal::Provider::Trait as _};
use Vine::Generated::{Empty, OpenTerminalRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Creates a PTY from the request options and returns an empty response.
///
/// # Errors
///
/// Returns `Status::internal` when `CreateTerminal` fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:OpenTerminalRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!("cocoon", "[CocoonService] Opening terminal: {}", Request.name);

	let Options = json!({
		"cwd": match Request.cwd.is_empty() { true => serde_json::Value::Null, false => json!(Request.cwd) },
		"name": Request.name,
		"shellArgs": Request.shell_args,
		"shellPath": match Request.shell_path.is_empty() { true => serde_json::Value::Null, false => json!(Request.shell_path) },
	});

	match Service.Environment.CreateTerminal(Options).await {
		Ok(Info) => {
			dev_log!("cocoon", "[CocoonService] Terminal created: {:?}", Info);

			Ok(Response::new(Empty {}))
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"error: [CocoonService] open_terminal failed: {}",
				Error
			);

			Err(Status::internal(format!("open_terminal: {}", Error)))
		},
	}
}
