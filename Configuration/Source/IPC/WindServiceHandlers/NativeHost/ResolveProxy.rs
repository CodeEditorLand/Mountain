//! Wire method: `nativeHost:resolveProxy`.
//!
//! Resolves proxy settings for a given URL. Returns `DIRECT` when no
//! proxy env var is set, or the var's value in PAC format when one is
//! configured. VS Code uses this before every authenticated HTTP request.

use serde_json::{Value, json};

pub fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let URL =
		(Arguments).get(0).and_then(::serde_json::Value::as_str).unwrap_or("");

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
