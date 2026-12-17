//! # Mountain::IPC::WindServiceHandlers::NativeHost::ResolveProxy
//!
//! ## What this is
//!
//! Wire method `nativeHost:resolveProxy`: resolves proxy settings for a URL
//! from `HTTPS_PROXY`/`HTTP_PROXY`/`ALL_PROXY` (either case) and returns a PAC
//! string (`PROXY host` or `SOCKS host`) or `DIRECT`.
//!
//! ## What it refuses
//!
//! - No proxy env var or an empty one: `DIRECT`.

use serde_json::{Value, json};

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
