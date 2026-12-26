//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Proxy_Settings: IE/WinINET proxy settings
//!
//! ## Contract
//!
//! - `Settings_From_Rows(Rows) -> Settings`: reads `ProxyEnable`,
//!   `ProxyServer`, `ProxyOverride`, `AutoConfigURL` and `AutoDetect` from
//!   parsed `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings`
//!   rows.
//! - `Parse_Proxy_Server(Server) -> Map`: parses either a single `host:port`
//!   (stored under `all`) or a per-scheme `http=...;https=...;socks=...` list.
//! - `Entries(Settings, Env, Url) -> Vec<Value>`: resolves a URL to the
//!   Chromium-style proxy list (`[{ kind: "PROXY", host: "host:port" }]`, `[{
//!   kind: "SOCKS", host }]` or `[{ kind: "DIRECT" }]`). Proxy environment
//!   variables win over the registry; `ProxyOverride` bypasses a matching host;
//!   per-scheme entries fall back `https -> http -> all -> socks` for secure
//!   URLs and `http -> all -> socks -> https` otherwise.
//! - `Config(Settings) -> Value`: answers the `@vscode/os-proxy-resolver`
//!   native-host config shape (`autoDetect`, `configuredPac`, `pac`,
//!   `platform`, `staticRules`, `wpadDhcp`, `wpadDns`).
//!
//! ## Limits
//!
//! - Reads only the registry values supplied; does not evaluate PAC scripts,
//!   run WPAD discovery, probe connectivity or handle credentials embedded in
//!   `ProxyServer`.
//! - An `AutoConfigURL` is reported but never downloaded or evaluated.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// IE/WinINET per-user proxy settings.
#[derive(Clone, Debug, Default)]
pub(crate) struct Settings {
	/// Whether the static proxy is enabled (`ProxyEnable != 0`).
	pub ProxyEnable:bool,

	/// Raw `ProxyServer` value.
	pub ProxyServer:String,

	/// Raw `ProxyOverride` bypass list.
	pub ProxyOverride:String,

	/// Configured PAC URL (`AutoConfigURL`), empty when unset.
	pub AutoConfigURL:String,

	/// Whether automatic proxy discovery (`AutoDetect`) was requested.
	pub AutoDetect:bool,
}

/// Builds `Settings` from parsed registry rows.
pub(crate) fn Settings_From_Rows(
	Rows:&BTreeMap<String, (String, String)>,
) -> Settings {
	let Text = |Name:&str| {
		Rows.get(Name)
			.map(|(_, Data)| Data.trim().to_string())
			.unwrap_or_default()
	};

	let Flag = |Name:&str| {
		match Rows.get(Name) {
			Some((Type, Data)) => {
				let Data = Data.trim();

				if Type == "DWORD" {
					let Hex = Data
						.strip_prefix("0x")
						.or_else(|| Data.strip_prefix("0X"))
						.unwrap_or(Data);

					!Hex.is_empty()
						&& Hex.chars().all(|C| C.is_ascii_hexdigit())
						&& u64::from_str_radix(Hex, 16).unwrap_or(0) != 0
				} else {
					matches!(
						Data.to_ascii_lowercase().as_str(),
						"1" | "true" | "yes" | "on"
					)
				}
			},

			None => false,
		}
	};

	Settings {
		AutoConfigURL:Text("AutoConfigURL"),

		AutoDetect:Flag("AutoDetect"),

		ProxyEnable:Flag("ProxyEnable"),

		ProxyOverride:Text("ProxyOverride"),

		ProxyServer:Text("ProxyServer"),
	}
}

/// Normalizes one endpoint (`http://host:port` -> `host:port`; an HTTPS proxy
/// keeps its `https://` prefix to signal TLS to the proxy).
fn Normalize_Endpoint(Endpoint:&str) -> String {
	let Endpoint = Endpoint.trim().trim_end_matches('/');

	if let Some(Rest) = Endpoint.strip_prefix("http://") {
		Rest.to_string()
	} else if let Some(Rest) = Endpoint.strip_prefix("https://") {
		format!("https://{Rest}")
	} else {
		Endpoint.to_string()
	}
}

/// Parses a `ProxyServer` value into a scheme -> endpoint map.
pub(crate) fn Parse_Proxy_Server(Server:&str) -> BTreeMap<String, String> {
	let mut Map = BTreeMap::new();

	let Trimmed = Server.trim();

	if Trimmed.is_empty() {
		return Map;
	}

	if !Trimmed.contains('=') {
		Map.insert(String::from("all"), Normalize_Endpoint(Trimmed));

		return Map;
	}

	for Part in Trimmed.split(';') {
		let Part = Part.trim();

		if Part.is_empty() {
			continue;
		}

		if let Some((Scheme, Endpoint)) = Part.split_once('=') {
			let Endpoint = Normalize_Endpoint(Endpoint);

			if !Endpoint.is_empty() {
				Map.insert(Scheme.trim().to_ascii_lowercase(), Endpoint);
			}
		}
	}

	Map
}

/// Chooses the endpoint for `Scheme` from a parsed `ProxyServer` map.
fn Select_Endpoint(
	Map:&BTreeMap<String, String>,

	Scheme:&str,
) -> Option<(&'static str, String)> {
	let Secure = matches!(Scheme, "https" | "wss");

	let Order:&[&'static str] = if Secure {
		&["https", "http", "all", "socks"]
	} else {
		&["http", "all", "socks", "https"]
	};

	for Key in Order {
		if let Some(Endpoint) = Map.get(*Key) {
			if !Endpoint.is_empty() {
				return Some((*Key, Endpoint.clone()));
			}
		}
	}

	None
}

/// Splits an endpoint (`[https://]host:port`) into host and port.
fn Split_Host_Port(Endpoint:&str) -> (String, u16) {
	let Without_Scheme = Endpoint
		.strip_prefix("https://")
		.or_else(|| Endpoint.strip_prefix("socks5://"))
		.or_else(|| Endpoint.strip_prefix("socks://"))
		.or_else(|| Endpoint.strip_prefix("http://"))
		.unwrap_or(Endpoint);

	let Host_Port = Without_Scheme
		.rsplit_once('@')
		.map(|(_, Host)| Host)
		.unwrap_or(Without_Scheme);

	if let Some(Rest) = Host_Port.strip_prefix('[') {
		if let Some((Host, After)) = Rest.split_once(']') {
			let Port = After
				.strip_prefix(':')
				.and_then(|P| P.parse::<u16>().ok())
				.unwrap_or(0);

			return (Host.to_string(), Port);
		}
	}

	match Host_Port.rsplit_once(':') {
		Some((Host, Port)) => {
			match Port.parse::<u16>() {
				Ok(Number) => (Host.to_string(), Number),

				Err(_) => (Host_Port.to_string(), 0),
			}
		},

		None => (Host_Port.to_string(), 0),
	}
}

/// Resolves `Url` from `Settings` (and `Env` first) into proxy entries.
pub(crate) fn Entries(
	Settings:&Settings,

	Env:&BTreeMap<String, String>,

	Url:&str,
) -> Vec<Value> {
	let From_Env = super::Env_Proxy::Fn(Url, Env);

	if From_Env != "DIRECT" {
		if let Some((Kind, Host)) = From_Env.split_once(' ') {
			if !Host.is_empty() {
				return vec![json!({ "host": Host, "kind": Kind })];
			}
		}
	}

	if !Settings.ProxyEnable || Settings.ProxyServer.trim().is_empty() {
		return vec![json!({ "kind": "DIRECT" })];
	}

	let (Scheme, Host, Port) = super::Env_Proxy::Parse_Url(Url);

	if super::Proxy_Bypass::Fn(&Settings.ProxyOverride, &Host, Some(Port)) {
		return vec![json!({ "kind": "DIRECT" })];
	}

	let Map = Parse_Proxy_Server(&Settings.ProxyServer);

	match Select_Endpoint(&Map, &Scheme) {
		Some((Key, Endpoint)) => {
			let Kind = if Key == "socks" { "SOCKS" } else { "PROXY" };

			vec![json!({ "host": Endpoint, "kind": Kind })]
		},

		None => vec![json!({ "kind": "DIRECT" })],
	}
}

/// Builds the native-host proxy config shape from `Settings`.
pub(crate) fn Config(Settings:&Settings) -> Value {
	let Map = Parse_Proxy_Server(&Settings.ProxyServer);

	let Endpoint = |Key:&str| -> Value {
		let Selected = Map.get(Key).or_else(|| Map.get("all"));

		match Selected {
			Some(Endpoint) if Settings.ProxyEnable && !Endpoint.is_empty() => {
				let (Host, Port) = Split_Host_Port(Endpoint);

				json!({ "enabled": true, "host": Host, "port": Port })
			},

			_ => json!({ "enabled": false }),
		}
	};

	let Pac_Enabled = !Settings.AutoConfigURL.is_empty();

	json!({
		"autoDetect": Settings.AutoDetect,
		"configuredPac": { "enabled": Pac_Enabled, "url": Settings.AutoConfigURL },
		"environment": {},
		"pac": match Pac_Enabled {
			true => json!({ "content": null, "url": Settings.AutoConfigURL }),
			false => Value::Null,
		},
		"platform": {
			"http": Endpoint("http"),
			"https": Endpoint("https"),
			"kind": "windows",
			"pac": { "enabled": Pac_Enabled },
			"proxy": Settings.ProxyServer,
			"proxyBypass": Settings.ProxyOverride,
			"socks": Endpoint("socks"),
		},
		"staticRules": [],
		"wpadDhcp": {},
		"wpadDns": {},
	})
}

#[cfg(test)]
mod Test {
	use std::collections::BTreeMap;

	use super::{
		Config,
		Entries,
		Parse_Proxy_Server,
		Settings,
		Settings_From_Rows,
	};

	fn Rows(Pairs:&[(&str, &str, &str)]) -> BTreeMap<String, (String, String)> {
		Pairs
			.iter()
			.map(|(Name, Type, Data)| {
				(Name.to_string(), (Type.to_string(), Data.to_string()))
			})
			.collect()
	}

	fn Settings_Of(Server:&str, Override:&str) -> Settings {
		Settings {
			AutoConfigURL:String::new(),

			AutoDetect:false,

			ProxyEnable:true,

			ProxyOverride:Override.to_string(),

			ProxyServer:Server.to_string(),
		}
	}

	#[test]
	fn Reads_Registry_Rows() {
		let Settings = Settings_From_Rows(&Rows(&[
			("ProxyEnable", "DWORD", "0x1"),
			("ProxyServer", "SZ", "http=10.0.0.1:3128;https=10.0.0.2:8443"),
			("ProxyOverride", "SZ", "<local>;*.internal"),
			("AutoConfigURL", "SZ", "http://wpad/proxy.pac"),
			("AutoDetect", "DWORD", "0x1"),
		]));

		assert!(Settings.ProxyEnable);

		assert!(Settings.AutoDetect);

		assert_eq!(
			Settings.ProxyServer,
			"http=10.0.0.1:3128;https=10.0.0.2:8443"
		);

		assert_eq!(Settings.AutoConfigURL, "http://wpad/proxy.pac");
	}

	#[test]
	fn Disabled_Proxy_Resolves_Direct() {
		let Settings =
			Settings { ProxyEnable:false, ..Settings_Of("10.0.0.1:3128", "") };

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://example.com"),
			vec![serde_json::json!({ "kind": "DIRECT" })]
		);
	}

	#[test]
	fn Per_Scheme_Endpoint_Selection() {
		let Settings =
			Settings_Of("http=10.0.0.1:3128;https=10.0.0.2:8443", "");

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "http://example.com"),
			vec!(
				serde_json::json!({ "host": "10.0.0.1:3128", "kind": "PROXY" })
			)
		);

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://example.com"),
			vec!(
				serde_json::json!({ "host": "10.0.0.2:8443", "kind": "PROXY" })
			)
		);
	}

	#[test]
	fn Single_Host_Applies_To_Every_Scheme() {
		let Settings = Settings_Of("10.0.0.1:3128", "");

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://example.com"),
			vec!(
				serde_json::json!({ "host": "10.0.0.1:3128", "kind": "PROXY" })
			)
		);

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "http://example.com"),
			vec!(
				serde_json::json!({ "host": "10.0.0.1:3128", "kind": "PROXY" })
			)
		);
	}

	#[test]
	fn Proxy_Override_Bypasses_Matching_Host() {
		let Settings =
			Settings_Of("10.0.0.1:3128", "<local>;*.internal;example.org");

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "http://intranet/"),
			vec!(serde_json::json!({ "kind": "DIRECT" }))
		);

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://api.internal"),
			vec!(serde_json::json!({ "kind": "DIRECT" }))
		);

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://example.org"),
			vec!(serde_json::json!({ "kind": "DIRECT" }))
		);

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://public.example.com"),
			vec!(
				serde_json::json!({ "host": "10.0.0.1:3128", "kind": "PROXY" })
			)
		);
	}

	#[test]
	fn Environment_Proxy_Takes_Precedence_Over_Registry() {
		let Settings = Settings_Of("10.0.0.1:3128", "");

		let Env:BTreeMap<String, String> =
			[("HTTPS_PROXY".to_string(), "http://env.proxy:8888".to_string())]
				.into_iter()
				.collect();

		assert_eq!(
			Entries(&Settings, &Env, "https://example.com"),
			vec!(
				serde_json::json!({ "host": "env.proxy:8888", "kind": "PROXY" })
			)
		);
	}

	#[test]
	fn Socks_Endpoint_Keeps_Socks_Kind() {
		let Settings = Settings_Of("socks=127.0.0.1:1080", "");

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://example.com"),
			vec!(
				serde_json::json!({ "host": "127.0.0.1:1080", "kind": "SOCKS" })
			)
		);
	}

	#[test]
	fn Parses_Single_And_Scheme_List_Forms() {
		let Single = Parse_Proxy_Server("http://10.0.0.1:3128/");

		assert_eq!(
			Single.get("all").map(String::as_str),
			Some("10.0.0.1:3128")
		);

		let List =
			Parse_Proxy_Server("http=10.0.0.1:3128; https=10.0.0.2:8443");

		assert_eq!(List.get("http").map(String::as_str), Some("10.0.0.1:3128"));

		assert_eq!(
			List.get("https").map(String::as_str),
			Some("10.0.0.2:8443")
		);
	}

	#[test]
	fn Config_Reports_Endpoints_And_Pac() {
		let Settings = Settings {
			AutoConfigURL:String::from("http://wpad.example/proxy.pac"),

			AutoDetect:true,

			..Settings_Of("http=10.0.0.1:3128;https=10.0.0.2:8443", "<local>")
		};

		let Value_ = Config(&Settings);

		assert_eq!(Value_["autoDetect"], true);

		assert_eq!(Value_["configuredPac"]["enabled"], true);

		assert_eq!(Value_["pac"]["url"], "http://wpad.example/proxy.pac");

		assert_eq!(Value_["platform"]["kind"], "windows");

		assert_eq!(Value_["platform"]["http"]["host"], "10.0.0.1");

		assert_eq!(Value_["platform"]["http"]["port"], 3128);

		assert_eq!(Value_["platform"]["https"]["port"], 8443);

		assert_eq!(Value_["platform"]["socks"]["enabled"], false);
	}
}
