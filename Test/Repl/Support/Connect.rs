//! # LibraryMountain::Test::ReplSmoke::Support::Connect: connect or skip gracefully
//!
//! ## Contract
//!
//! - `Fn() -> Option<Connection>`: resolves `Endpoint::Fn()`, connects with a
//!   bounded timeout and applies the read/write timeout from `Timeout::Fn`.
//!   Returns `None` and prints a one-line skip notice when nothing is listening
//!   on the loopback port - unless `LAND_REPL_REQUIRE` is truthy, in which case
//!   it panics with launch instructions so a CI job that expects a live app
//!   fails loudly.
//!
//! ## Limits
//!
//! - A successful connect is not proof the peer is DebugREPL; the `ping` test
//!   is what proves the wire contract (a wrong or silent peer fails there).
//! - Does not start, stop or signal the app; does not retry.

/// How long to wait for the loopback TCP handshake before treating the port
/// as having no listener.
const HANDSHAKE: Duration = Duration::from_millis(750);

/// Connects to the loopback REPL, or returns `None` with a skip notice.
pub fn Fn() -> Option<Connection> {
	let Endpoint = Endpoint::Fn();

	let Address: SocketAddr = Endpoint.Address();

	match TcpStream::connect_timeout(&Address, HANDSHAKE) {
		Ok(Stream) => {
			let Limit = Timeout::Fn();

			let _ = Stream.set_read_timeout(Some(Limit));

			let _ = Stream.set_write_timeout(Some(Limit));

			Some(Connection::New(Stream).expect("clone DebugREPL stream"))
		},

		Err(Cause) => {
			if Require::Fn() {
				panic!(
					"LAND_REPL_REQUIRE is set but no DebugREPL is listening on \
					 {Address}: {Cause}. Build Mountain with `--features DebugREPL`, \
					 launch the package with `DebugREPL=1` (optional \
					 `DebugREPLPort=<port>`), then rerun `cargo test -p Mountain \
					 --test ReplSmoke` with `LAND_REPL_PORT=<port>`."
				);
			}

			eprintln!(
				"[ReplSmoke] skipped: no DebugREPL listening on {Address} ({Cause}). \
				 Run a Mountain build with the `DebugREPL` feature and `DebugREPL=1` \
				 to exercise this test; set LAND_REPL_REQUIRE=1 to fail instead of \
				 skipping."
			);

			None
		},
	}
}

use std::{
	net::{SocketAddr, TcpStream},
	time::Duration,
};

use super::{Connection::Connection, Endpoint, Require, Timeout};
