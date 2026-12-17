//! # Mountain::IPC::WindServiceHandlers::Terminal::LocalPTYFreePortKillProcess
//!
//! ## What this is
//!
//! Wire method `localPty:freePortKillProcess`: kills whatever process holds the
//! TCP port in argument 0 so a new terminal can bind it; on Unix uses
//! `lsof -t -i :<port>` then `kill -9` each PID.
//!
//! ## What it refuses
//!
//! - Port `0` or non-Unix platforms: no-op returning `null`; command failures
//!   are ignored.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_u64;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Port = arg_u64(&Arguments, 0) as u16;

	if Port > 0 {
		#[cfg(unix)]
		{
			let Out = tokio::process::Command::new("lsof")
				.args(["-t", "-i", &format!(":{}", Port)])
				.output()
				.await;

			match Out {
				Ok(O) => {
					let Pids = String::from_utf8_lossy(&O.stdout);

					for PID in Pids.split_whitespace() {
						match PID.parse::<u32>() {
							Ok(P) => {
								let _ = tokio::process::Command::new("kill")
									.args(["-9", &P.to_string()])
									.status()
									.await;
							},

							Err(_) => {},
						}
					}
				},

				Err(_) => {},
			}
		}
	}

	Ok(Value::Null)
}
