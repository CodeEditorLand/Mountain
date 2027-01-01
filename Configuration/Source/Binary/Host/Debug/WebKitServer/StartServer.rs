//! # LibraryMountain::Binary::Host::Debug::WebKitServer::StartServer: accept loop
//!
//! ## Contract
//!
//! - `Fn()`: binds `127.0.0.1:<DebugServer::MountainPort()>` (logging and
//!   returning when the bind fails), logs the listening URL and spawns a thread
//!   per connection that calls `HandleConnection::Fn`.
//!
//! ## Limits
//!
//! - No authentication or TLS; accept errors are logged and the loop continues.

/// Main server loop listening for TCP connections; logs and returns when the
/// listener cannot bind.
pub(super) fn Fn() {

	let port = DebugServer::MountainPort();

	let listener = M!(Take_Ok(TcpListener::bind(("127.0.0.1", port)), l, e, {
		Hosted::BestEffort_Stderr!(
			"[WebkitDebug] Failed to bind to 127.0.0.1:{}: {}",

			port,

			e
		);

		return;
	}));

	Hosted::BestEffort_Stderr!(
		"[WebkitDebug] Mountain layer listening on http://127.0.0.1:{} \
		 (mode={:?})",
		port,

		DebugServer::Mode()
	);

	for stream in listener.incoming() {
		match stream {
			Ok(mut stream) => {
				let window_opt = M!(Locked(Window)).clone();

				Hosted::Execution::Spawn::Thread("land-thread", 0, move || {
					match HandleConnection::Fn(&window_opt, &mut stream) {
						Err(e) => {
							Hosted::BestEffort_Stderr!(
								"[WebkitDebug] Connection error: {}",

								e
							);
						},

						Ok(_) => {},
					}
				}).expect("Hosted thread spawn");
			},

			Err(e) => {
				Hosted::BestEffort_Stderr!("[WebkitDebug] Accept error: {}", e)
			},
		}
	}
}

use std::net::TcpListener;

use Common::Probe::DebugServer;

use super::{HandleConnection, Window::Static as Window};
