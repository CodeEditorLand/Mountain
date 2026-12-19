//! # Mountain::IPC::WindServiceHandlers::NativeHost::ResolveProxy: resolves a proxy PAC string
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: reads the URL from argument 0,
//!   selects `HTTPS_PROXY`/`https_proxy` when it starts with `https` else
//!   `HTTP_PROXY`/`http_proxy`, falls back to `ALL_PROXY`/`all_proxy`, and
//!   returns `"PROXY <host>"`, `"SOCKS <host>"` or `"DIRECT"`.
//! - `MUST` return `"DIRECT"` when no proxy variable is set or the value is
//!   empty (mechanism: `match` arm `_ => Ok(json!("DIRECT"))`).
//! - `MUST` strip the `socks5://`/`socks4://`/`socks://` or `http://`/`https://`
//!   prefix before answering.
//!
//! ## Limits
//!
//! - Does not parse `no_proxy` or test connectivity.
//! - Only checks whether the URL starts with `https`; other schemes use the
//!   HTTP variables.
//! - A missing or non-string argument yields `"DIRECT"`.

use serde_json::{Value, json};

/// Resolves the proxy for argument 0 from the process environment.
///
/// Always returns `Ok` with a PAC string or `"DIRECT"`.
pub fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let URL = M!(Arguments |> Key(0) |> Texted |> Or(""));

	let Scheme = if URL.starts_with("https") { "HTTPS" } else { "HTTP" };

	let ProxyEnvironmentValue = std::env::var(format!("{}_PROXY", Scheme))
		.or_else(|_| std::env::var(format!("{}_proxy", Scheme.to_lowercase())))
		.or_else(|_| std::env::var("ALL_PROXY"))
		.or_else(|_| std::env::var("all_proxy"));

	match ProxyEnvironmentValue {
		Ok(P) if !P.is_empty() => {
			let Lower = P.to_lowercase();

			let (Keyword, Host) = if Lower.starts_with("socks") {
				let H = P
					.trim_start_matches("socks5://")
					.trim_start_matches("socks4://")
					.trim_start_matches("socks://");

				("SOCKS", H)
			} else {
				let H = P
					.trim_start_matches("http://")
					.trim_start_matches("https://");

				("PROXY", H)
			};

			Ok(json!(format!("{} {}", Keyword, Host)))
		},

		_ => Ok(json!("DIRECT")),
	}
}
