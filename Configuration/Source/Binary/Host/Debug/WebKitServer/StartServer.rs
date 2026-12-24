//! # LibraryMountain::Binary::Host::Debug::WebKitServer::StartServer: accept loop
//!
//! ## Contract
//!
//! - `Fn()`: binds `127.0.0.1:<DebugServer::MountainPort()>` (logging and
//!   returning when the bind fails), logs the listening URL and spawns a
//!   thread per connection that calls `HandleConnection::Fn`.
//!
//! ## Limits
//!
//! - No authentication or TLS; accept errors are logged and the loop continues.

/// Main server loop listening for TCP connections; logs and returns when the
/// listener cannot bind.
pub(super) fn Fn() {
	let port = DebugServer::MountainPort();

	let listener = M!(Take_Ok(TcpListener::bind(("127.0.0.1", port)), l, e, {
		eprintln!("[WebkitDebug] Failed to bind to 127.0.0.1:{}: {}", port, e);

		return;
	}));

	eprintln!(
		"[WebkitDebug] Mountain layer listening on http://127.0.0.1:{} \
		 (mode={:?})",
		port,
		DebugServer::Mode()
	);

	for stream in listener.incoming() {
		match stream {
			Ok(mut stream) => {
				let window_opt = M!(Locked(Window)).clone();

				std::thread::spawn(move || {
					match HandleConnection::Fn(&window_opt, &mut stream) {
						Err(e) => {
							eprintln!("[WebkitDebug] Connection error: {}", e);
						},

						Ok(_) => {},
					}
				});
			},

			Err(e) => eprintln!("[WebkitDebug] Accept error: {}", e),
		}
	}
}

use std::net::TcpListener;

use super::HandleConnection;
use super::Window::Static as Window;
use Common::Probe::DebugServer;
