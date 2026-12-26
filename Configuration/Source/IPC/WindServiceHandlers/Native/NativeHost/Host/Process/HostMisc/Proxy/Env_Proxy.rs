//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Env_Proxy: environment proxy resolution
//!
//! ## Contract
//!
//! - `Fn(Url, Env) -> String`: resolves `Url` from proxy environment variables
//!   in `Env` and answers a PAC string (`"PROXY host:port"`, `"SOCKS
//!   host:port"`) or `"DIRECT"`.
//! - For `https`/`wss` URLs the candidate order is `HTTPS_PROXY`,
//!   `https_proxy`, `ALL_PROXY`, `all_proxy`; other schemes use `HTTP_PROXY`,
//!   `http_proxy`, `ALL_PROXY`, `all_proxy`.
//! - `NO_PROXY`/`no_proxy` patterns are honoured through `Proxy_Bypass`: a
//!   matching host answers `"DIRECT"` before any proxy variable is read.
//! - `Bypassed(Url, Env) -> bool`: reports whether `NO_PROXY`/`no_proxy`
//!   excludes `Url`'s host; callers that also consult OS settings use this to
//!   stop before a static registry proxy is selected.
//! - Credentials (`user:pass@`) and trailing paths are stripped from the proxy
//!   value; `socks*://` values answer `SOCKS`, every other value answers
//!   `PROXY`.
//! - `Parse_Url(Url) -> (Scheme, Host, Port)`: extracts the lowercased scheme,
//!   host (brackets stripped, userinfo removed) and effective port (`443` for
//!   `https`/`wss`, `80` otherwise).
//!
//! ## Limits
//!
//! - Reads only the process environment map handed in; does not query OS proxy
//!   settings, PAC scripts or WPAD.
//! - An empty or host-less proxy value falls through to the next candidate.

/// Resolves `Url` from `Env` into a PAC string or `"DIRECT"`.
pub(crate) fn Fn(
	Url:&str,

	Env:&std::collections::BTreeMap<String, String>,
) -> String {
	if Bypassed(Url, Env) {
		return String::from("DIRECT");
	}

	let (Scheme, ..) = Parse_Url(Url);

	let Secure = matches!(Scheme.as_str(), "https" | "wss");

	let Names:&[&str] = if Secure {
		&["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"]
	} else {
		&["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"]
	};

	for Name in Names {
		if let Some(Value) = Env.get(*Name) {
			if let Some(Entry) = Pac_Entry(Value) {
				return Entry;
			}
		}
	}

	String::from("DIRECT")
}

/// Reports whether `NO_PROXY`/`no_proxy` in `Env` excludes `Url`'s host.
pub(crate) fn Bypassed(
	Url:&str,

	Env:&std::collections::BTreeMap<String, String>,
) -> bool {
	let (_, Host, Port) = Parse_Url(Url);

	["NO_PROXY", "no_proxy"]
		.iter()
		.filter_map(|Name| Env.get(*Name))
		.any(|Patterns| super::Proxy_Bypass::Fn(Patterns, &Host, Some(Port)))
}

/// Converts one proxy environment value into a PAC entry.
pub(crate) fn Pac_Entry(Value:&str) -> Option<String> {
	let Value = Value.trim();

	if Value.is_empty() {
		return None;
	}

	let (Scheme, Rest) = match Value.split_once("://") {
		Some((Scheme, Rest)) => (Scheme.to_ascii_lowercase(), Rest),

		None => (String::from("http"), Value),
	};

	let Keyword = if Scheme.starts_with("socks") { "SOCKS" } else { "PROXY" };

	let Authority = Rest
		.split(|C:char| C == '/' || C == '?' || C == '#')
		.next()
		.unwrap_or("");

	let Host_Port = Authority
		.rsplit_once('@')
		.map(|(_, Host)| Host)
		.unwrap_or(Authority)
		.trim();

	if Host_Port.is_empty() {
		return None;
	}

	Some(format!("{} {}", Keyword, Host_Port))
}

/// Extracts `(lowercased scheme, host, effective port)` from a URL.
pub(crate) fn Parse_Url(Url:&str) -> (String, String, u16) {
	let Lower = Url.trim().to_ascii_lowercase();

	let (Scheme, Rest) = match Lower.split_once("://") {
		Some((Scheme, Rest)) => (Scheme.to_string(), Rest),

		None => (String::from("http"), Lower.as_str()),
	};

	let Default_Port =
		if matches!(Scheme.as_str(), "https" | "wss") { 443 } else { 80 };

	let Authority = Rest
		.split(|C:char| C == '/' || C == '?' || C == '#')
		.next()
		.unwrap_or("");

	let Host_Port =
		Authority.rsplit_once('@').map(|(_, Host)| Host).unwrap_or(Authority);

	if let Some(After) = Host_Port.strip_prefix('[') {
		if let Some((Host, Rest)) = After.split_once(']') {
			let Port = Rest
				.strip_prefix(':')
				.and_then(|Text| Text.parse::<u16>().ok())
				.unwrap_or(Default_Port);

			return (Scheme, Host.to_string(), Port);
		}
	}

	match Host_Port.rsplit_once(':') {
		Some((Host, Port))
			if !Host.contains(':')
				&& !Port.is_empty()
				&& Port.chars().all(|C| C.is_ascii_digit()) =>
		{
			(
				Scheme,
				Host.to_string(),
				Port.parse::<u16>().unwrap_or(Default_Port),
			)
		},

		_ => (Scheme, Host_Port.to_string(), Default_Port),
	}
}

#[cfg(test)]
mod Test {
	use std::collections::BTreeMap;

	use super::Fn as Resolve;

	fn Env(Pairs:&[(&str, &str)]) -> BTreeMap<String, String> {
		Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect()
	}

	#[test]
	fn Scheme_Specific_Variable_Wins() {
		let Map = Env(&[
			("HTTP_PROXY", "http://10.0.0.1:3128"),
			("HTTPS_PROXY", "http://10.0.0.2:8443"),
		]);

		assert_eq!(Resolve("http://example.com", &Map), "PROXY 10.0.0.1:3128");

		assert_eq!(Resolve("https://example.com", &Map), "PROXY 10.0.0.2:8443");
	}

	#[test]
	fn Socks_Value_Answers_Socks_Keyword() {
		let Map = Env(&[("ALL_PROXY", "socks5h://user:pass@127.0.0.1:1080/")]);

		assert_eq!(
			Resolve("https://example.com", &Map),
			"SOCKS 127.0.0.1:1080"
		);
	}

	#[test]
	fn No_Proxy_Bypasses_Matching_Host() {
		let Map = Env(&[
			("HTTPS_PROXY", "http://10.0.0.2:8443"),
			("NO_PROXY", ".internal,localhost"),
		]);

		assert_eq!(Resolve("https://api.internal", &Map), "DIRECT");

		assert_eq!(Resolve("https://example.com", &Map), "PROXY 10.0.0.2:8443");
	}

	#[test]
	fn Missing_Or_Empty_Values_Answer_Direct() {
		assert_eq!(Resolve("https://example.com", &Env(&[])), "DIRECT");

		assert_eq!(
			Resolve("https://example.com", &Env(&[("HTTPS_PROXY", "  ")])),
			"DIRECT"
		);
	}

	#[test]
	fn Parse_Url_Extracts_Port_And_Host() {
		assert_eq!(
			super::Parse_Url("https://User:Pass@Example.COM:9443/a?b=1"),
			(String::from("https"), String::from("example.com"), 9443)
		);

		assert_eq!(
			super::Parse_Url("http://example.com"),
			(String::from("http"), String::from("example.com"), 80)
		);
	}
}
