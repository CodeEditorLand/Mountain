//! # Mountain::RPC::CocoonService::Terminal::OpenTerminal
//!
//! ## What this is
//!
//! Spawns a new PTY via `Terminal::Provider::Trait::CreateTerminal`, building
//! the options JSON `TerminalStateDTO::Create` expects (`name`, `shellPath`,
//! `shellArgs`, `cwd`; empty `shellPath`/`cwd` become `null`).
//!
//! ## What it refuses
//!
//! - Create failures: logged and returned as `Status::internal` with
//!   `"open_terminal: …"`.
use serde_json::json;
use tonic::{Response, Status};
use Common::{Terminal, Terminal::Provider::Trait as _};
use Vine::Generated::{Empty, OpenTerminalRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
