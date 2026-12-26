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
//!   Embedded `user:pass@` credentials are stripped from the endpoint and
//!   reported separately by `Parse_Proxy_Credentials(Server) -> Map`.
//! - `Endpoint_Parts(Endpoint) -> (Option<Credentials>, String)`:
//!   percent-decodes `user:password@` userinfo (the password may be empty) and
//!   returns the normalized endpoint without userinfo.
//! - `Entries(Settings, Env, Url) -> Vec<Value>`: resolves a URL to the
//!   Chromium-style proxy list (`[{ kind: "PROXY", host: "host:port" }]`, `[{
//!   kind: "SOCKS", host }]` or `[{ kind: "DIRECT" }]`). Proxy environment
//!   variables win over the registry; `NO_PROXY`/`no_proxy` and `ProxyOverride`
//!   bypass a matching host before any static proxy is selected; per-scheme
//!   entries fall back `https -> http -> all -> socks` for secure URLs and
//!   `http -> all -> socks -> https` otherwise. Resolved entries never carry
//!   credentials.
//! - `Config(Settings) -> Value`: answers the `@vscode/os-proxy-resolver`
//!   native-host config shape (`autoDetect`, `configuredPac`, `pac`,
//!   `platform`, `staticRules`, `wpadDhcp`, `wpadDns`). Each enabled
//!   `platform.http`/`https`/`socks` entry adds `username`/`password` when the
//!   selected `ProxyServer` endpoint embedded credentials.
//! - `Pac_Kind(Url) -> Pac_Url_Kind`: classifies an `AutoConfigURL` as `Unset`,
//!   `Http`, `Https`, `File` or `Invalid` without fetching it.
//!
//! ## Limits
//!
//! - Reads only the registry values supplied; does not evaluate PAC scripts,
//!   run WPAD discovery or probe connectivity.
//! - An `AutoConfigURL` is detected and reported (`configuredPac.kind`,
//!   `configuredPac.state = "unknown"`, `pac.kind`, `pac.source =
//!   "configured"`, `content = null`) but never downloaded or evaluated: there
//!   is no JavaScript engine dependency in this crate to run `FindProxyForURL`.
//!   `wpadDhcp`/`wpadDns` report `{ "state": "unsupported" }` because no DHCP
//!   or DNS WPAD probe runs.
//! - Credentials come only from `ProxyServer` userinfo (not from Windows
//!   Credential Manager); they are returned to the native-host caller in
//!   `platform` config and never in `Entries`.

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

/// Credentials embedded in one `ProxyServer` endpoint (`user:pass@host:port`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Credentials {
	/// Percent-decoded user name.
	pub Username:String,

	/// Percent-decoded password (empty when the userinfo had no `:`).
	pub Password:String,
}

/// How a configured `AutoConfigURL` is addressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pac_Url_Kind {
	/// No `AutoConfigURL` is configured.
	Unset,

	/// `http://` PAC URL.
	Http,

	/// `https://` PAC URL.
	Https,

	/// `file://` PAC URL.
	File,

	/// A non-empty value that is not a supported PAC URL.
	Invalid,
}

/// Classifies a configured `AutoConfigURL` without fetching or evaluating it.
pub(crate) fn Pac_Kind(Url:&str) -> Pac_Url_Kind {
	let Url = Url.trim();

	if Url.is_empty() {
		return Pac_Url_Kind::Unset;
	}

	if Url.chars().any(|C| C.is_whitespace() || C.is_control()) {
		return Pac_Url_Kind::Invalid;
	}

	let Lower = Url.to_ascii_lowercase();

	let (Kind, Rest) = if let Some(Rest) = Lower.strip_prefix("https://") {
		(Pac_Url_Kind::Https, Rest)
	} else if let Some(Rest) = Lower.strip_prefix("http://") {
		(Pac_Url_Kind::Http, Rest)
	} else if let Some(Rest) = Lower.strip_prefix("file://") {
		(Pac_Url_Kind::File, Rest)
	} else {
		return Pac_Url_Kind::Invalid;
	};

	if Rest.is_empty() {
		return Pac_Url_Kind::Invalid;
	}

	if Kind != Pac_Url_Kind::File {
		let Authority = Rest
			.split(|C:char| C == '/' || C == '?' || C == '#')
			.next()
			.unwrap_or("");

		if Authority.is_empty() {
			return Pac_Url_Kind::Invalid;
		}
	}

	Kind
}

/// Stable string name for a PAC URL classification.
fn Pac_Kind_Name(Kind:Pac_Url_Kind) -> &'static str {
	match Kind {
		Pac_Url_Kind::Unset => "none",

		Pac_Url_Kind::Http => "http",

		Pac_Url_Kind::Https => "https",

		Pac_Url_Kind::File => "file",

		Pac_Url_Kind::Invalid => "invalid",
	}
}

/// Decodes `%XX` escapes in a userinfo component.
fn Percent_Decode(Text:&str) -> String {
	let Bytes = Text.as_bytes();

	let mut Decoded:Vec<u8> = Vec::with_capacity(Bytes.len());

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if Bytes[Index] == b'%' && Index + 2 < Bytes.len() {
			let High = (Bytes[Index + 1] as char).to_digit(16);

			let Low = (Bytes[Index + 2] as char).to_digit(16);

			if let (Some(High), Some(Low)) = (High, Low) {
				Decoded.push((High * 16 + Low) as u8);

				Index += 3;

				continue;
			}
		}

		Decoded.push(Bytes[Index]);

		Index += 1;
	}

	String::from_utf8_lossy(&Decoded).into_owned()
}

/// Splits `[scheme://][user[:pass]@]host:port[/path]` into credentials and the
/// normalized endpoint without userinfo (`http://` dropped, `https://` kept to
/// signal TLS to the proxy).
fn Endpoint_Parts(Endpoint:&str) -> (Option<Credentials>, String) {
	let Endpoint = Endpoint.trim().trim_end_matches('/');

	let (Scheme_Prefix, Rest) =
		if let Some(Rest) = Endpoint.strip_prefix("https://") {
			("https://", Rest)
		} else if let Some(Rest) = Endpoint.strip_prefix("http://") {
			("", Rest)
		} else if let Some(Rest) = Endpoint.strip_prefix("socks5://") {
			("socks5://", Rest)
		} else if let Some(Rest) = Endpoint.strip_prefix("socks://") {
			("socks://", Rest)
		} else {
			("", Endpoint)
		};

	let (Authority, Tail) =
		match Rest.find(|C:char| C == '/' || C == '?' || C == '#') {
			Some(Index) => (&Rest[..Index], &Rest[Index..]),

			None => (Rest, ""),
		};

	let (Userinfo, Host_Port) = match Authority.rsplit_once('@') {
		Some((Userinfo, Host_Port)) => (Some(Userinfo), Host_Port),

		None => (None, Authority),
	};

	let Credentials = Userinfo.map(|Userinfo| {
		let (Username, Password) =
			Userinfo.split_once(':').unwrap_or((Userinfo, ""));

		Credentials {
			Username:Percent_Decode(Username),

			Password:Percent_Decode(Password),
		}
	});

	(Credentials, format!("{Scheme_Prefix}{Host_Port}{Tail}"))
}

/// Normalizes one endpoint and drops any embedded credentials.
fn Normalize_Endpoint(Endpoint:&str) -> String { Endpoint_Parts(Endpoint).1 }

/// Parses a `ProxyServer` value into endpoints and embedded credentials.
fn Parse_Server_Parts(
	Server:&str,
) -> (BTreeMap<String, String>, BTreeMap<String, Credentials>) {
	let mut Map = BTreeMap::new();

	let mut Credentials = BTreeMap::new();

	let Trimmed = Server.trim();

	if Trimmed.is_empty() {
		return (Map, Credentials);
	}

	if !Trimmed.contains('=') {
		let (Creds, Endpoint) = Endpoint_Parts(Trimmed);

		if !Endpoint.is_empty() {
			Map.insert(String::from("all"), Endpoint);

			if let Some(Creds) = Creds {
				Credentials.insert(String::from("all"), Creds);
			}
		}

		return (Map, Credentials);
	}

	for Part in Trimmed.split(';') {
		let Part = Part.trim();

		if Part.is_empty() {
			continue;
		}

		if let Some((Scheme, Endpoint)) = Part.split_once('=') {
			let (Creds, Endpoint) = Endpoint_Parts(Endpoint);

			if !Endpoint.is_empty() {
				let Key = Scheme.trim().to_ascii_lowercase();

				Map.insert(Key.clone(), Endpoint);

				if let Some(Creds) = Creds {
					Credentials.insert(Key, Creds);
				} else {
					Credentials.remove(&Key);
				}
			}
		}
	}

	(Map, Credentials)
}

/// Parses a `ProxyServer` value into a scheme -> endpoint map (credentials
/// stripped).
pub(crate) fn Parse_Proxy_Server(Server:&str) -> BTreeMap<String, String> {
	Parse_Server_Parts(Server).0
}

/// Parses the credentials embedded in a `ProxyServer` value per scheme key.
pub(crate) fn Parse_Proxy_Credentials(
	Server:&str,
) -> BTreeMap<String, Credentials> {
	Parse_Server_Parts(Server).1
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
	// A `NO_PROXY` match excludes the URL from every proxy source, including
	// the static registry proxy below; `Env_Proxy::Fn` answers `"DIRECT"` both
	// for a bypass and for "no environment proxy", so test the bypass first.
	if super::Env_Proxy::Bypassed(Url, Env) {
		return vec![json!({ "kind": "DIRECT" })];
	}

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
	let (Map, Credentials) = Parse_Server_Parts(&Settings.ProxyServer);

	let Endpoint = |Key:&str| -> Value {
		let Selected = Map
			.get(Key)
			.map(|Endpoint| (Key, Endpoint))
			.or_else(|| Map.get("all").map(|Endpoint| ("all", Endpoint)));

		match Selected {
			Some((Selected_Key, Endpoint))
				if Settings.ProxyEnable && !Endpoint.is_empty() =>
			{
				let (Host, Port) = Split_Host_Port(Endpoint);

				let mut Entry =
					json!({ "enabled": true, "host": Host, "port": Port });

				if let Some(Creds) = Credentials.get(Selected_Key) {
					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							String::from("username"),
							json!(Creds.Username),
						);

						Object.insert(
							String::from("password"),
							json!(Creds.Password),
						);
					}
				}

				Entry
			},

			_ => json!({ "enabled": false }),
		}
	};

	let Pac_Enabled = !Settings.AutoConfigURL.is_empty();

	let Pac_Kind = Pac_Kind(&Settings.AutoConfigURL);

	let Pac_Name = Pac_Kind_Name(Pac_Kind);

	let Pac_State = match Pac_Kind {
		Pac_Url_Kind::Unset => "disabled",

		// A URL is configured but this host never downloads or evaluates it.
		_ => "unknown",
	};

	json!({
		"autoDetect": Settings.AutoDetect,
		"configuredPac": {
			"enabled": Pac_Enabled,
			"kind": Pac_Name,
			"state": Pac_State,
			"url": Settings.AutoConfigURL,
		},
		"environment": {},
		"pac": match Pac_Enabled {
			true => json!({
				"content": null,
				"kind": Pac_Name,
				"source": "configured",
				"url": Settings.AutoConfigURL,
			}),
			false => Value::Null,
		},
		"platform": {
			"http": Endpoint("http"),
			"https": Endpoint("https"),
			"kind": "windows",
			"pac": { "enabled": Pac_Enabled, "kind": Pac_Name },
			"proxy": Settings.ProxyServer,
			"proxyBypass": Settings.ProxyOverride,
			"socks": Endpoint("socks"),
		},
		"staticRules": [],
		// No DHCP or DNS WPAD probe runs in this host.
		"wpadDhcp": { "state": "unsupported" },
		"wpadDns": { "state": "unsupported" },
	})
}

#[cfg(test)]
mod Test {
	use std::collections::BTreeMap;

	use super::{
		Config,
		Entries,
		Pac_Kind,
		Pac_Url_Kind,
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

	#[test]
	fn ProxyServer_Credentials_Are_Stripped_From_Entries_And_Reported() {
		let Settings = Settings_Of(
			"http=user%40corp:p%3Ass@10.0.0.1:3128;https=10.0.0.2:8443",
			"",
		);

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

		let Value_ = Config(&Settings);

		assert_eq!(Value_["platform"]["http"]["username"], "user@corp");

		assert_eq!(Value_["platform"]["http"]["password"], "p:ss");

		assert!(Value_["platform"]["https"].get("username").is_none());

		assert_eq!(
			Parse_Proxy_Server("http=user:pass@10.0.0.1:3128")
				.get("http")
				.map(String::as_str),
			Some("10.0.0.1:3128")
		);
	}

	#[test]
	fn Single_Endpoint_Credentials_Apply_To_Every_Scheme() {
		let Settings = Settings_Of("user:secret@10.0.0.1:3128", "");

		assert_eq!(
			Entries(&Settings, &BTreeMap::new(), "https://example.com"),
			vec!(
				serde_json::json!({ "host": "10.0.0.1:3128", "kind": "PROXY" })
			)
		);

		let Value_ = Config(&Settings);

		assert_eq!(Value_["platform"]["http"]["username"], "user");

		assert_eq!(Value_["platform"]["http"]["password"], "secret");

		assert_eq!(Value_["platform"]["https"]["username"], "user");

		assert_eq!(Value_["platform"]["https"]["port"], 3128);
	}

	#[test]
	fn No_Proxy_Environment_Bypasses_Registry_Proxy() {
		let Settings = Settings_Of("10.0.0.1:3128", "");

		let Env:BTreeMap<String, String> = [
			("HTTPS_PROXY".to_string(), "http://env.proxy:8888".to_string()),
			("NO_PROXY".to_string(), "internal.example".to_string()),
		]
		.into_iter()
		.collect();

		assert_eq!(
			Entries(&Settings, &Env, "https://api.internal.example"),
			vec!(serde_json::json!({ "kind": "DIRECT" }))
		);

		assert_eq!(
			Entries(&Settings, &Env, "https://example.com"),
			vec!(
				serde_json::json!({ "host": "env.proxy:8888", "kind": "PROXY" })
			)
		);
	}

	#[test]
	fn AutoConfigURL_Is_Detected_And_Reported_Without_Evaluation() {
		assert_eq!(Pac_Kind(""), Pac_Url_Kind::Unset);

		assert_eq!(
			Pac_Kind("http://wpad.example/proxy.pac"),
			Pac_Url_Kind::Http
		);

		assert_eq!(
			Pac_Kind("HTTPS://wpad.example/proxy.pac"),
			Pac_Url_Kind::Https
		);

		assert_eq!(Pac_Kind("file:///etc/proxy.pac"), Pac_Url_Kind::File);

		assert_eq!(Pac_Kind("ftp://wpad/proxy.pac"), Pac_Url_Kind::Invalid);

		assert_eq!(Pac_Kind("http:///proxy.pac"), Pac_Url_Kind::Invalid);

		assert_eq!(Pac_Kind("http://wpad/a b.pac"), Pac_Url_Kind::Invalid);

		let Settings = Settings {
			AutoConfigURL:String::from("http://wpad.example/proxy.pac"),

			AutoDetect:true,

			..Settings_Of("", "")
		};

		let Value_ = Config(&Settings);

		assert_eq!(Value_["configuredPac"]["kind"], "http");

		assert_eq!(Value_["configuredPac"]["state"], "unknown");

		assert_eq!(Value_["pac"]["content"], serde_json::Value::Null);

		assert_eq!(Value_["pac"]["kind"], "http");

		assert_eq!(Value_["pac"]["source"], "configured");

		assert_eq!(Value_["platform"]["pac"]["kind"], "http");

		assert_eq!(Value_["wpadDhcp"]["state"], "unsupported");

		assert_eq!(Value_["wpadDns"]["state"], "unsupported");

		let Invalid = Settings {
			AutoConfigURL:String::from("ftp://wpad/proxy.pac"),
			..Settings
		};

		assert_eq!(Config(&Invalid)["configuredPac"]["kind"], "invalid");
	}
}
