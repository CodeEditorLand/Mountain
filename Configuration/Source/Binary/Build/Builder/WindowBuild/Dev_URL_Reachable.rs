//! # LibraryMountain::Binary::Build::Builder::WindowBuild::Dev_URL_Reachable: dev-server reachability probe
//!
//! ## Contract
//!
//! - `Fn(URL) -> bool`: parses `URL`, resolves its host, and returns `true`
//!   only when at least one resolved address accepts a TCP connection within
//!   the bounded timeout.
//!
//! ## Limits
//!
//! - TCP connect only: does not perform an HTTP/TLS request or verify that the
//!   server speaks the frontend protocol.
//! - Host resolution is delegated to the OS resolver and can still block on a
//!   slow DNS server.

/// Returns `true` when `URL`'s host accepts a TCP connection within 50 ms.
///
/// A listening loopback server accepts in well under a millisecond, so 50 ms
/// still recognizes a live dev server. A closed port on Windows retries the
/// SYN for ~2 s, so the shorter bound caps the main-thread stall paid before
/// window creation on every static debug launch without a dev server.
pub(super) fn Fn(URL: &str) -> bool {
	let Ok(Parsed) = URL.parse::<tauri::Url>() else {
		return false;
	};

	let Some(Host) = Parsed.host_str() else {
		return false;
	};

	let Some(Port) = Parsed.port_or_known_default() else {
		return false;
	};

	// `host_str` brackets IPv6 literals; `ToSocketAddrs` expects the bare
	// address.
	let Host = Host.trim_start_matches('[').trim_end_matches(']');

	let Ok(Addrs) = (Host, Port).to_socket_addrs() else {
		return false;
	};

	Addrs.into_iter().any(|Addr| {
		TcpStream::connect_timeout(&Addr, Duration::from_millis(50)).is_ok()
	})
}

use std::{
	net::{TcpStream, ToSocketAddrs},
	time::Duration,
};
