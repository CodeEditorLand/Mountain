//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::ResolveProxy: resolves a proxy PAC string
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: reads the URL from argument 0,
//!   selects `HTTPS_PROXY`/`https_proxy` when its scheme is `https`/`wss` else
//!   `HTTP_PROXY`/`http_proxy`, falls back to `ALL_PROXY`/`all_proxy`, and
//!   returns `"PROXY <host>"`, `"SOCKS <host>"` or `"DIRECT"`.
//! - `MUST` return `"DIRECT"` when no proxy variable is set, every value is
//!   empty, or `NO_PROXY`/`no_proxy` bypasses the URL host (mechanism:
//!   `Env_Proxy::Fn`).
//! - `MUST` strip the `socks5://`/`socks5h://`/`socks4://`/`socks4a://`/ `socks://`
//!   or `http://`/`https://` prefix, embedded credentials and any trailing path
//!   before answering.
//! - `NO_PROXY`/`no_proxy` supports `*`, `<local>`, domain suffixes, globs and
//!   IPv4 CIDR blocks through `HostMisc::Proxy::Proxy_Bypass`.
//!
//! ## Limits
//!
//! - Does not query the Windows registry, macOS `scutil`, PAC scripts or WPAD
//!   (`readProxyConfigWithPackage`/`resolveProxyWithPackage` own those).
//! - Does not test connectivity.
//! - A missing or non-string argument is treated as an `http` URL.

/// Resolves the proxy for argument 0 from the process environment.
///
/// Always returns `Ok` with a PAC string or `"DIRECT"`.
pub fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let URL = M!(Arguments |> Key(0) |> Texted |> Or(""));

	let Env:std::collections::BTreeMap<String, String> =
		Hosted::Environment::Read::Vars().into_iter().collect();

	Ok(json!(crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Env_Proxy::Fn(&URL, &Env)))
}

#[cfg(test)]
mod Test {
	use std::collections::BTreeMap;

	use crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Env_Proxy::Fn as Env_Proxy;

	#[test]
	fn HTTPS_Uses_HTTPS_Variable_And_Strips_Scheme() {
		let Env:BTreeMap<String, String> = [
			("HTTP_PROXY".to_string(), "http://10.0.0.1:3128".to_string()),
			(
				"HTTPS_PROXY".to_string(),
				"http://user:secret@10.0.0.2:8443/".to_string(),
			),
		]
		.into_iter()
		.collect();

		assert_eq!(
			Env_Proxy("https://example.com/path", &Env),
			"PROXY 10.0.0.2:8443"
		);

		assert_eq!(
			Env_Proxy("http://example.com", &Env),
			"PROXY 10.0.0.1:3128"
		);
	}

	#[test]
	fn All_Proxy_Fallback_Supports_Socks() {
		let Env:BTreeMap<String, String> =
			[("ALL_PROXY".to_string(), "socks5://127.0.0.1:1080".to_string())]
				.into_iter()
				.collect();

		assert_eq!(
			Env_Proxy("https://example.com", &Env),
			"SOCKS 127.0.0.1:1080"
		);
	}

	#[test]
	fn No_Proxy_Makes_Resolved_Result_Direct() {
		let Env:BTreeMap<String, String> = [
			("HTTPS_PROXY".to_string(), "http://10.0.0.2:8443".to_string()),
			("no_proxy".to_string(), "localhost, .corp.internal".to_string()),
		]
		.into_iter()
		.collect();

		assert_eq!(Env_Proxy("https://git.corp.internal", &Env), "DIRECT");

		assert_eq!(
			Env_Proxy("https://example.com", &Env),
			"PROXY 10.0.0.2:8443"
		);
	}
}

use serde_json::{Value, json};
