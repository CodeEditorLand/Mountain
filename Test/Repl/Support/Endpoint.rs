//! # LibraryMountain::Test::ReplSmoke::Support::Endpoint: loopback REPL endpoint
//!
//! ## Contract
//!
//! - `Fn() -> Endpoint`: host `127.0.0.1` and port from `LAND_REPL_PORT`
//!   (trimmed `u16`), defaulting to `5051` — the same default as Mountain's
//!   `DebugREPLPort`.
//! - `Endpoint::Address() -> SocketAddr`: the loopback socket address.
//!
//! ## Limits
//!
//! - Loopback only: the REPL refuses a non-local bind, so no host override is
//!   offered. An unparseable or zero `LAND_REPL_PORT` falls back to `5051`.

/// The loopback endpoint a REPL client dials.
pub struct Endpoint {

	pub Port:u16,
}

impl Endpoint {

	/// The loopback socket address for this port.
	pub fn Address(&self) -> std::net::SocketAddr {
		std::net::SocketAddr::from(([127, 0, 0, 1], self.Port))
	}
}

/// Resolves the loopback endpoint from the environment.
pub fn Fn() -> Endpoint {

	let Port = std::env::var("LAND_REPL_PORT")
		.ok()
		.and_then(|Each| Each.trim().parse::<u16>().ok())
		.filter(|Each| *Each != 0)
		.unwrap_or(5051);

	Endpoint { Port }
}
