//! # Providers::AsExternalUri: resolve a MainThread external URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   reads the URI from the object `uri` field or the first positional value
//!   (MainThread `$asExternalUri(uri, options)`), renders a `UriComponents`
//!   object back to a full URL string (keeping the `file:` scheme, unlike
//!   `Parameters::Uri` which returns a bare path for `file` components),
//!   parses it as a URL, resolves it through `ResolveWithTunnel`, and returns
//!   a `UriComponents`-shaped object `{scheme, authority, path, query,
//!   fragment, uri}` (`Components`).
//! - `Components(&Url) -> Value`: the shared reply shape
//!   `{scheme, authority, path, query, fragment, uri}` where `uri` is the
//!   resolved URI string; `Fn`, `Window.AsExternalUri` (MainThread
//!   `$asExternalUri`) and the `env:asExternalUri`/`env:resolveExternalUri`
//!   IPC handler all return it, so the live paths agree on the resolved
//!   authority.
//! - `Resolve(&Url, &MountainEnvironment) -> Result<Url, String>`: the shared
//!   resolver used by `Fn` and `EnvironmentProvider::AsExternalUri`. It MUST
//!   rewrite a loopback URI through an existing tunnel entry from
//!   `Feature.MainThread.Services.Tunnels` when one matches its local or
//!   remote port, swapping the URI authority to the tunnel's `localAddress`
//!   (object `{host, port}` or a URL/`host:port` string); refuse a loopback
//!   URI that needs a tunnel (`VSCODE_REMOTE_NAME` set, or the tunnel provider
//!   is active / has a remote tunnel service) but has no matching entry with
//!   `TunnelUnavailable:<host>:<port>`; and leave a non-loopback URI or a
//!   non-remote loopback URI unchanged.
//! - `ResolveWithTunnel(&Url, &MountainEnvironment) -> Result<Url, String>`:
//!   `Resolve` first; when it reports `TunnelUnavailable`, the tunnel provider
//!   is active and the URI is loopback, it opens a tunnel on demand by sending
//!   `tunnel.forwardPort` (`{ tunnelOptions: { remoteAddress: { host, port },
//!   label }, tunnelCreationOptions: {} }`) to the provider's sidecar
//!   (`TunnelProvider` `"provider"` entry's `sidecar`, default `cocoon-main`),
//!   records the returned tunnel descriptor in `Services.Tunnels` and rewrites
//!   the URI to the tunnel's local address. A provider error string, missing
//!   `localAddress` or transport failure returns an explicit error.
//! - `MUST` fall back to `file:///` when the URI does not parse in `Fn`,
//!   matching the `env:asExternalUri` IPC handler (mechanism: `or_else`).
//! - Refuses an invalid tunnel `localAddress` or a fallback URL parse failure
//!   with `-32000` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `Resolve` only uses tunnel state that already exists; on-demand opening
//!   is available through the async `ResolveWithTunnel` used by both `Fn` and
//!   `EnvironmentProvider::AsExternalUri`.
//! - Does not map a remote authority to a different external host: the
//!   resolved URI keeps the requested scheme, path, query and fragment and
//!   only swaps its authority to a tunnel's local address.
//! - On-demand opening trusts the extension host's tunnel DTO; it does not
//!   wait for `onDidChangeTunnels` or close the tunnel when the URI is no
//!   longer used.
//! - A bare filesystem path is treated as an invalid URL and becomes `file:///`
//!   (the IPC handler has the same limit).
//! - The `VSCodeAPI/env/asExternalUri` manual tile is a pure echo decision
//!   with no `MountainEnvironment`/tunnel state; it is a non-tunnel
//!   compatibility path and does not call `ResolveWithTunnel`.
//! - The `$asExternalUri` options are not read: `allowTunneling: false` is not
//!   honored, so a loopback URI is still rewritten when a tunnel matches (or
//!   refused when one is needed and the tunnel provider is inactive).

use serde_json::{Value, json};
use tonic::Response;
use url::Url;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Per-request timeout for opening a tunnel on demand.
const TunnelForwardTimeoutMilliseconds:u64 = 15_000;

/// Returns true for a loopback host name (`localhost`, `127.0.0.1`, `::1`).
pub fn IsLoopback(Host:&str) -> bool {
	matches!(
		Host
			.trim_matches(|Character| Character == '[' || Character == ']')
			.to_ascii_lowercase()
			.as_str(),
		"localhost" | "127.0.0.1" | "::1"
	)
}

/// Reads `{ host, port }` from a tunnel address value.
fn AddressOf(Address:&Value) -> Option<(String, u16)> {
	let Host = Address.get("host").and_then(Value::as_str)?.to_string();

	let Port = Address.get("port").and_then(Value::as_u64)?;

	u16::try_from(Port).ok().map(|Port| (Host, Port))
}

/// Resolves a tunnel's local address from an object or a URL/`host:port` string.
pub fn LocalAddressOf(Tunnel:&Value) -> Option<(String, u16)> {
	match Tunnel.get("localAddress") {
		Some(Value::Object(_)) => {
			AddressOf(Tunnel.get("localAddress")?)
		},

		Some(Value::String(Text)) => {
			let Trimmed = Text.trim();

			if Trimmed.is_empty() {
				return None;
			}

			let Parsed = if Trimmed.contains("://") {
				Url::parse(Trimmed).ok()?
			} else {
				Url::parse(&format!("http://{}", Trimmed)).ok()?
			};

			let Host = Parsed.host_str()?.to_string();

			let Port = Parsed.port_or_known_default()?;

			Some((Host, Port))
		},

		_ => None,
	}
}

/// Returns the existing tunnel entry whose local or remote port matches.
pub fn TunnelForPort(
	Environment:&MountainEnvironment,

	Port:u16,
) -> Option<Value> {
	let Services =
		&Environment.ApplicationState.Feature.MainThread.Services;

	for Tunnel in Services.Tunnels.Values() {
		let Local = LocalAddressOf(&Tunnel);

		let Remote = Tunnel
			.get("remoteAddress")
			.and_then(AddressOf);

		let LocalMatches = Local
			.as_ref()
			.map(|(_, LocalPort)| *LocalPort == Port)
			.unwrap_or(false);

		let RemoteMatches = Remote
			.as_ref()
			.map(|(_, RemotePort)| *RemotePort == Port)
			.unwrap_or(false);

		if LocalMatches || RemoteMatches {
			return Some(Tunnel);
		}
	}

	None
}

/// Returns true when the extension host has an active tunnel provider.
pub fn TunnelProviderActive(Environment:&MountainEnvironment) -> bool {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
		.Get("active")
		.and_then(|Value| Value.as_bool())
		.unwrap_or(false)
}

/// Returns the sidecar that owns the registered tunnel provider.
pub fn TunnelProviderSideCar(Environment:&MountainEnvironment) -> String {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
		.Get("provider")
		.and_then(|Provider| {
			Provider
				.get("sidecar")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		})
		.unwrap_or_else(|| "cocoon-main".to_string())
}

/// Stores a tunnel descriptor in `Services.Tunnels` keyed the same way
/// `openTunnel` keys it (`<host>:<port>` of the remote address, falling back
/// to the local address).
pub fn RecordTunnel(Environment:&MountainEnvironment, Tunnel:&Value) {
	let Key = Tunnel
		.get("remoteAddress")
		.and_then(AddressOf)
		.or_else(|| LocalAddressOf(Tunnel))
		.map(|(Host, Port)| format!("{}:{}", Host, Port));

	if let Some(Key) = Key {
		Environment
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.Tunnels
			.Insert(Key, Tunnel.clone());
	}
}

/// Returns true when loopback addresses need a tunnel to be externally reachable.
pub fn NeedsTunnel(Environment:&MountainEnvironment) -> bool {
	let RemoteName = std::env::var("VSCODE_REMOTE_NAME")
		.ok()
		.filter(|Value| !Value.trim().is_empty());

	if RemoteName.is_some() {
		return true;
	}

	if TunnelProviderActive(Environment) {
		return true;
	}

	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
		.Get("remote")
		.is_some()
}

/// Rewrites the parsed URI's host and port to the tunnel's local address.
pub fn WithAuthority(
	Parsed:&Url,

	Host:&str,

	Port:u16,
) -> Option<Url> {
	let mut Resolved = Parsed.clone();

	let Formatted = if Host.contains(':') && !Host.starts_with('[') {
		format!("[{}]", Host)
	} else {
		Host.to_string()
	};

	Resolved.set_host(Some(&Formatted)).ok()?;

	Resolved.set_port(Some(Port)).ok()?;

	Some(Resolved)
}

/// Resolves `Parsed` against the existing tunnel/remote state.
///
/// # Errors
///
/// Returns `TunnelUnavailable:<host>:<port>` when a loopback URI needs a tunnel
/// but no tunnel entry matches, and `TunnelAddressInvalid:<host>:<port>` when
/// the matching tunnel's local address cannot be applied.
pub fn Resolve(
	Parsed:&Url,
	Environment:&MountainEnvironment,
) -> Result<Url, String> {
	let Host = Parsed.host_str().unwrap_or("").to_string();

	let Port = Parsed.port_or_known_default();

	if !(IsLoopback(&Host) && Port.is_some()) {
		return Ok(Parsed.clone());
	}

	let PortValue = Port.unwrap_or(0);

	match TunnelForPort(Environment, PortValue) {
		Some(Tunnel) => {
			LocalAddressOf(&Tunnel)
				.and_then(|(LocalHost, LocalPort)| {
					WithAuthority(Parsed, &LocalHost, LocalPort)
				})
				.ok_or_else(|| {
					format!(
						"TunnelAddressInvalid:{}:{}",
						Host, PortValue
					)
				})
		},

		None => {
			if NeedsTunnel(Environment) {
				Err(format!(
					"TunnelUnavailable:{}:{}",
					Host, PortValue
				))
			} else {
				Ok(Parsed.clone())
			}
		},
	}
}

/// Resolves `URI`, opening a tunnel on demand through the extension tunnel
/// provider when the URI is a loopback remote address and no tunnel exists.
///
/// # Errors
///
/// Returns the `Resolve` refusal, a `TunnelProviderError:<message>` string from
/// the extension tunnel provider, `TunnelAddressInvalid:<host>:<port>` when the
/// returned tunnel has no usable local address, or the transport failure text.
pub async fn ResolveWithTunnel(
	URI:&Url,
	Environment:&MountainEnvironment,
) -> Result<Url, String> {
	match Resolve(URI, Environment) {
		Ok(Resolved) => Ok(Resolved),

		Err(Reason) => {
			if !TunnelProviderActive(Environment) {
				return Err(Reason);
			}

			let Host = URI.host_str().unwrap_or("").to_string();

			let Some(Port) = URI.port_or_known_default() else {
				return Err(Reason);
			};

			if !IsLoopback(&Host) {
				return Err(Reason);
			}

			let SideCar = TunnelProviderSideCar(Environment);

			let Payload = json!({
				"tunnelCreationOptions": {},
				"tunnelOptions": {
					"label": format!("Port {} ({})", Port, Host),
					"remoteAddress": { "host": Host, "port": Port },
				},
			});

			let Reply = crate::Vine::Client::SendRequest::Fn(
				&SideCar,
				"tunnel.forwardPort".to_string(),
				Payload,
				TunnelForwardTimeoutMilliseconds,
			)
			.await
			.map_err(|Error| format!("{} ({})", Reason, Error))?;

			let Tunnel = match &Reply {
				Value::String(Message) => {
					return Err(format!(
						"TunnelProviderError:{}",
						Message
					));
				},

				Value::Object(Object) => Object
					.get("tunnel")
					.cloned()
					.unwrap_or_else(|| Reply.clone()),

				_ => return Err(Reason),
			};

			let Some((LocalHost, LocalPort)) = LocalAddressOf(&Tunnel) else {
				return Err(format!(
					"TunnelAddressInvalid:{}:{}",
					Host, Port
				));
			};

			RecordTunnel(Environment, &Tunnel);

			WithAuthority(URI, &LocalHost, LocalPort).ok_or_else(|| {
				format!("TunnelAddressInvalid:{}:{}", Host, Port)
			})
		},
	}
}

/// Renders a resolved URI as the shared `UriComponents`-shaped reply: the
/// five `URI.revive()` fields plus the resolved `uri` string.
pub fn Components(Resolved:&Url) -> Value {
	json!({
		"authority": Resolved.authority(),
		"fragment": Resolved.fragment().unwrap_or(""),
		"path": Resolved.path(),
		"query": Resolved.query().unwrap_or(""),
		"scheme": Resolved.scheme(),
		"uri": Resolved.as_str(),
	})
}

/// Renders a URI-shaped request value (string, `{uri}`, or a `UriComponents`
/// object) as a full URL string, keeping the `file:` scheme.
fn UriTextOf(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Array(Items) => Items.first().map(UriTextOf).unwrap_or_default(),

		Value::Object(Map) => {
			if let Some(Inner) = Map.get("uri") {
				let Text = UriTextOf(Inner);

				if !Text.is_empty() {
					return Text;
				}
			}

			for Key in ["external", "value"] {
				if let Some(Text) = Map.get(Key).and_then(Value::as_str) {
					if !Text.is_empty() {
						return Text.to_string();
					}
				}
			}

			let Some(Scheme) = Map
				.get("scheme")
				.and_then(Value::as_str)
				.filter(|Each| !Each.is_empty())
			else {
				return String::new();
			};

			let Authority =
				Map.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Map.get("path").and_then(Value::as_str).unwrap_or("");

			let Query = Map.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Map.get("fragment").and_then(Value::as_str).unwrap_or("");

			let mut Text = format!("{}:", Scheme);

			if !Authority.is_empty() {
				Text.push_str("//");
				Text.push_str(Authority);
			}

			if !Path.is_empty() {
				if !Authority.is_empty() && !Path.starts_with('/') {
					Text.push('/');
				}

				Text.push_str(Path);
			}

			if !Query.is_empty() {
				Text.push('?');
				Text.push_str(Query);
			}

			if !Fragment.is_empty() {
				Text.push('#');
				Text.push_str(Fragment);
			}

			Text
		},

		_ => String::new(),
	}
}

/// Resolves the request URI against tunnel/remote state (opening a tunnel on
/// demand when the provider is active) and returns its components.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let URIStr = UriTextOf(&Params);

	let Parsed = match URIStr.parse::<Url>().or_else(|_| Url::parse("file:///")) {
		Ok(Parsed) => Parsed,

		Err(Why) => {
			return super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("asExternalUri: {}", Why),
			)
		},
	};

	match ResolveWithTunnel(&Parsed, Environment).await {
		Ok(Resolved) => super::super::FileSystem::Ok::Fn(
			RequestID,
			&Components(&Resolved),
		),

		Err(Reason) => super::super::FileSystem::Err::Fn(
			RequestID,
			-32000,
			format!("asExternalUri: {}", Reason),
		),
	}
}
