//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service: GitHub channel lease, credential and request owner
//!
//! ## Contract
//!
//! - `AcquireAnonymous(Arguments)`: registers one anonymous client lease for the
//!   caller-generated `clientId` (default github.com endpoints, no token); a
//!   duplicate lease is refused as a channel error; answers `null`.
//! - `AcquireClient(Arguments, Environment)`: resolves the caller's
//!   authorization context through the existing authentication owner
//!   (`Common::Authentication::ContractAuthentication::GetSessions` with
//!   `silent: true`), stores the account lease (token plus normalized
//!   REST/GraphQL endpoints) and answers the upstream `ClientResponse` tuple
//!   `[{ type: 'success', value: <resolved authorization> }, null]`; a
//!   resolution failure answers the upstream error tuple.
//! - `ReleaseClient(Arguments)` / `CancelRequest(Arguments)`: drop one lease and
//!   flag one pending request as cancelled; both answer `null`.
//! - `Request(Arguments)`: executes one `ApiRequestMessage` tuple
//!   `[envelope, bodyText]` for target `rest`, `graphql` or `rawContent` and
//!   answers the upstream `ApiResponseMessage` tuple `[success, bodyText]` or
//!   the serialized error tuple. Targets `missionControl` and `connectors`
//!   have no Land endpoint and answer a typed `validation` error instead of a
//!   fake success.
//! - `ResolveClientWire` / `GetTokenWire`: serve the `githubCredentials`
//!   channel methods from the same credential owner: `resolveClient` answers
//!   `{ authorization, apiBaseUri, graphQlUri }` and `getToken` answers the
//!   session access token (or `null` when no session exists).
//! - `MUST` refuse GraphQL without a session, anonymous non-read REST
//!   requests, raw-content non-text requests and paths that escape the
//!   configured API endpoint (mechanism: `Result` with typed `Kind`).
//! - `MUST` derive endpoints from the authorization server exactly like the
//!   built-in GitHub authentication extension: github.com defaults
//!   (`https://api.github.com`, `https://api.github.com/graphql`,
//!   `https://raw.githubusercontent.com`), `*.ghe.com` cloud host
//!   (`https://api.<host>`, `.../graphql`), otherwise enterprise
//!   (`https://<host>/api/v3`, `https://<host>/api/graphql`).
//! - `MUST` serialize failures in the upstream GitHub wire error shape
//!   (`request`, `timeout` with `requestDispatched`, `cancelled`) so the stock
//!   renderer provider deserializes them unchanged.
//! - `MUST` reuse the shared outbound HTTP client
//!   (`ExtensionManagement::Gallery::Transport::Client`); no second client.
//!
//! ## Limits
//!
//! - Leases and pending cancellation flags are process-wide; there is no
//!   per-connection isolation because Mountain has no shared-process connection
//!   context. A lease is keyed by the caller's `clientId`.
//! - Manual redirects (`redirect: 'manual'`), request priority/cache/retry
//!   policy, and server-side GraphQL error decoding are not modelled; a manual
//!   redirect answers a typed `validation` error and the others are ignored.
//! - Raw-content downloads are GET-only and read the response text without the
//!   upstream byte cap; cancellation is checked before dispatch and after the
//!   response arrives, not mid-request.
//! - `missionControl` and `connectors` endpoints are not configured; a request
//!   for them answers a typed `validation` error.
//! - `GetTokenWire` answers `null` when the session is absent instead of
//!   prompting; the credential broker never opens an interactive flow.

/// One stored GitHub client lease.
#[derive(Clone)]
struct Lease {
	/// The resolved authorization context for an account lease, `None` anonymous.
	Authorization:Option<Value>,

	/// The session access token (empty for an anonymous lease).
	Token:String,

	/// The normalized REST API base URI.
	ApiBaseUri:String,

	/// The normalized GraphQL endpoint URI.
	GraphQlUri:String,

	/// The raw-content base URI, when the endpoint set names one.
	RawBaseUri:Option<String>,
}

/// The process-wide lease table and pending-request cancellation flags.
struct ServiceState {
	Leases:BBTreeMap<String, Lease>,

	Pending:BBTreeMap<String, Arc<AtomicBool>>,
}

/// One authorization context read from a `githubCredentials` or `acquireClient` call.
struct AuthorizationRequest {
	ProviderID:String,

	SessionID:String,

	AccountID:Option<String>,

	Scopes:Vec<String>,

	AuthorizationServer:Option<String>,
}

/// One resolved account credential.
struct GatewayClient {
	Authorization:Value,

	Token:String,

	ApiBaseUri:String,

	GraphQlUri:String,

	RawBaseUri:Option<String>,
}

/// One typed GitHub request failure.
struct GatewayError {
	Message:String,

	Kind:&'static str,
}

/// One HTTP send configuration.
struct Ship {
	Url:String,

	Method:String,

	Token:Option<String>,

	Accept:Option<String>,

	Body:Option<String>,

	Deadline:Option<f64>,

	OmitBody:bool,

	ApiBase:Option<String>,
}

/// The process-wide GitHub service state.
fn State() -> &'static Mutex<ServiceState> {
	static Shared:OnceLock<Mutex<ServiceState>> = OnceLock::new();

	Shared.get_or_init(|| {
		Mutex::new(ServiceState { Leases:BBTreeMap::new(), Pending:BBTreeMap::new() })
	})
}

/// Locks the service state, recovering a poisoned guard.
fn Locked() -> MutexGuard<'static, ServiceState> {
	match State().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

/// Formats the upstream error response tuple for one typed request error.
fn RequestErrorResponse(Message:&str, Kind:&str) -> Value {
	json!([
		{ "type": "error", "error": { "type": "request", "message": Message, "kind": Kind } },
		null
	])
}

/// Formats the upstream error response tuple for one `GatewayError`.
fn ErrorResponse(Error:&GatewayError) -> Value {
	RequestErrorResponse(&Error.Message, Error.Kind)
}

/// Formats the upstream serialized cancellation response tuple.
fn CancelledResponse() -> Value {
	json!([{ "type": "error", "error": { "type": "cancelled" } }, null])
}

/// Formats the upstream serialized timeout response tuple.
fn TimeoutResponse(RequestDispatched:bool) -> Value {
	json!([
		{ "type": "error", "error": { "type": "timeout", "requestDispatched": RequestDispatched } },
		null
	])
}

/// Returns the string field `Key` of a JSON object, when present and a string.
fn FieldText<'a>(Object:&'a Value, Key:&str) -> Option<&'a str> {
	Object.get(Key).and_then(Value::as_str)
}

/// Reads the caller-generated `clientId` of request arguments.
fn ClientIDOf(Arguments:&[Value], Wire:&str) -> Result<String, String> {
	Arguments
		.first()
		.and_then(|Each| FieldText(Each, "clientId"))
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| format!("{Wire}: missing clientId"))
}

/// Reads one authorization context, refusing a missing provider or session id.
fn AuthorizationOf(Value:&Value) -> Result<AuthorizationRequest, GatewayError> {
	let ProviderID = FieldText(Value, "providerId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| GatewayError {
			Message:String::from("GitHub authorization context is missing providerId"),

			Kind:"validation",
		})?;

	let SessionID = FieldText(Value, "sessionId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| GatewayError {
			Message:String::from("GitHub authorization context is missing sessionId"),

			Kind:"validation",
		})?;

	let Scopes:Vec<String> = Value
		.get("scopes")
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	Ok(AuthorizationRequest {
		ProviderID,

		SessionID,

		AccountID:FieldText(Value, "accountId").map(str::to_string),

		Scopes,

		AuthorizationServer:FieldText(Value, "authorizationServer").map(str::to_string),
	})
}

/// Whether every requested scope is granted by the session (case-insensitive).
fn ScopesMatch(Granted:&[String], Requested:&[String]) -> bool {
	Requested.iter().all(|Wanted| {
		Granted
			.iter()
			.any(|Each| Each.eq_ignore_ascii_case(Wanted))
	})
}

/// Normalizes one trusted HTTPS API base URI (no credentials, query or fragment).
fn NormalizeReadApiBase(Text:&str) -> Result<String, GatewayError> {
	let Invalid = || GatewayError {
		Message:String::from("Invalid GitHub read API endpoint"),

		Kind:"validation",
	};

	let Parsed = Url::parse(Text).map_err(|_| Invalid())?;

	if Parsed.scheme() != "https"
		|| !Parsed.username().is_empty()
		|| Parsed.password().is_some()
		|| Parsed.query().is_some()
		|| Parsed.fragment().is_some()
	{
		return Err(Invalid());
	}

	Ok(Parsed.as_str().trim_end_matches('/').to_string())
}

/// Derives the GitHub endpoints for an optional enterprise authorization server.
fn DeriveEndpoints(
	AuthorizationServer:Option<&str>,
) -> Result<(String, String, Option<String>), GatewayError> {
	let DotCom = || {
		(
			String::from("https://api.github.com"),

			String::from("https://api.github.com/graphql"),

			Some(String::from("https://raw.githubusercontent.com")),
		)
	};

	let Some(Server) = AuthorizationServer.filter(|Each| !Each.is_empty()) else {
		return Ok(DotCom());
	};

	let Ok(Parsed) = Url::parse(Server) else {
		return Ok(DotCom());
	};

	let Some(Host) = Parsed.host_str() else {
		return Ok(DotCom());
	};

	if matches!(Host, "github.com" | "www.github.com" | "api.github.com") {
		return Ok(DotCom());
	}

	let Scheme = match Parsed.scheme() {
		"" => "https",

		Other => Other,
	};

	if Host.ends_with(".ghe.com") {
		return Ok((
			format!("{Scheme}://api.{Host}"),

			format!("{Scheme}://api.{Host}/graphql"),

			None,
		));
	}

	Ok((
		format!("{Scheme}://{Host}/api/v3"),

		format!("{Scheme}://{Host}/api/graphql"),

		None,
	))
}


/// Looks up the authorized session in the existing authentication owner.
async fn SessionOf(
	Request:&AuthorizationRequest,

	Environment:&MountainEnvironment,
) -> Result<Option<Common::Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession>, GatewayError> {
	let Sessions = Environment
		.GetSessions(
			Request.ProviderID.clone(),

			Request.Scopes.clone(),

			Some(json!({ "silent": true })),
		)
		.await
		.map_err(|Error| GatewayError {
			Message:format!("GitHub session lookup failed: {Error}"),

			Kind:"authentication",
		})?;

	Ok(Sessions.into_iter().find(|Each| Each.ID == Request.SessionID))
}

/// Resolves one authorization context into a client lease credential.
async fn ResolveAuthorization(
	Request:&AuthorizationRequest,

	Environment:&MountainEnvironment,
) -> Result<GatewayClient, GatewayError> {
	let Some(Session) = SessionOf(Request, Environment).await? else {
		return Err(GatewayError {
			Message:String::from("GitHub session is not available"),

			Kind:"authentication",
		});
	};

	if let Some(AccountID) = &Request.AccountID {
		if &Session.Account.ID != AccountID {
			return Err(GatewayError {
				Message:String::from("GitHub credential callback returned a different grant"),

				Kind:"authentication",
			});
		}
	}

	if !ScopesMatch(&Session.Scopes, &Request.Scopes) || Session.AccessToken.is_empty() {
		return Err(GatewayError {
			Message:String::from("GitHub credential callback returned a different grant"),

			Kind:"authentication",
		});
	}

	let (ApiBase, GraphQl, RawBase) =
		DeriveEndpoints(Request.AuthorizationServer.as_deref())?;

	let ApiBaseUri = NormalizeReadApiBase(&ApiBase)?;

	let GraphQlUri = NormalizeReadApiBase(&GraphQl)?;

	let ApiUrl = Url::parse(&ApiBaseUri).map_err(|_| GatewayError {
		Message:String::from("Invalid GitHub read API endpoint"),

		Kind:"validation",
	})?;

	let GraphUrl = Url::parse(&GraphQlUri).map_err(|_| GatewayError {
		Message:String::from("Invalid GitHub read API endpoint"),

		Kind:"validation",
	})?;

	if ApiUrl.scheme() != GraphUrl.scheme()
		|| ApiUrl.host_str() != GraphUrl.host_str()
		|| ApiUrl.port_or_known_default() != GraphUrl.port_or_known_default()
	{
		return Err(GatewayError {
			Message:String::from("GitHub credential callback returned mismatched endpoints"),

			Kind:"validation",
		});
	}

	let mut Authorization = json!({
		"providerId": Request.ProviderID,
		"sessionId": Request.SessionID,
		"accountId": Session.Account.ID,
		"scopes": Request.Scopes,
	});

	if let Some(Server) = &Request.AuthorizationServer {
		if let Value::Object(Object) = &mut Authorization {
			Object.insert(String::from("authorizationServer"), json!(Server));
		}
	}

	Ok(GatewayClient {
		Authorization,

		Token:Session.AccessToken,

		ApiBaseUri,

		GraphQlUri,

		RawBaseUri:RawBase,
	})
}

/// Registers one anonymous client lease (`github:acquireAnonymousClient`).
pub(crate) fn AcquireAnonymous(Arguments:&[Value]) -> Result<Value, String> {
	let ClientID = ClientIDOf(Arguments, "github:acquireAnonymousClient")?;

	let mut Guard = Locked();

	if Guard.Leases.contains_key(&ClientID) {
		return Err(String::from("GitHub client lease already exists"));
	}

	Guard.Leases.insert(
		ClientID,

		Lease {
			Authorization:None,

			Token:String::new(),

			ApiBaseUri:String::from("https://api.github.com"),

			GraphQlUri:String::from("https://api.github.com/graphql"),

			RawBaseUri:Some(String::from("https://raw.githubusercontent.com")),
		},
	);

	Ok(Value::Null)
}

/// Registers one account client lease (`github:acquireClient`).
pub(crate) async fn AcquireClient(
	Arguments:&[Value],

	Environment:&MountainEnvironment,
) -> Result<Value, String> {
	let ClientID = ClientIDOf(Arguments, "github:acquireClient")?;

	let Authorization = Arguments
		.first()
		.and_then(|Each| Each.get("authorization"))
		.cloned()
		.unwrap_or(Value::Null);

	{
		let Guard = Locked();

		if Guard.Leases.contains_key(&ClientID) {
			return Err(String::from("GitHub client lease already exists"));
		}
	}

	let Request = match AuthorizationOf(&Authorization) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse(&Error)),
	};

	match ResolveAuthorization(&Request, Environment).await {
		Ok(Client) => {
			{
				let mut Guard = Locked();

				Guard.Leases.insert(
					ClientID,

					Lease {
						Authorization:Some(Client.Authorization.clone()),

						Token:Client.Token,

						ApiBaseUri:Client.ApiBaseUri,

						GraphQlUri:Client.GraphQlUri,

						RawBaseUri:Client.RawBaseUri,
					},
				);
			}

			Ok(json!([
				{ "type": "success", "value": Client.Authorization },
				null
			]))
		},

		Err(Error) => Ok(ErrorResponse(&Error)),
	}
}

/// Drops one client lease (`github:releaseClient`).
pub(crate) fn ReleaseClient(Arguments:&[Value]) -> Result<Value, String> {
	let ClientID = ClientIDOf(Arguments, "github:releaseClient")?;

	let mut Guard = Locked();

	Guard.Leases.remove(&ClientID);

	Ok(Value::Null)
}

/// Flags one pending request as cancelled (`github:cancelRequest`).
pub(crate) fn CancelRequest(Arguments:&[Value]) -> Result<Value, String> {
	let Object = Arguments
		.first()
		.ok_or_else(|| String::from("github:cancelRequest: missing request"))?;

	let ClientID = FieldText(Object, "clientId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| String::from("github:cancelRequest: missing clientId"))?;

	let RequestID = FieldText(Object, "requestId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| String::from("github:cancelRequest: missing requestId"))?;

	let mut Guard = Locked();

	if let Some(Flag) = Guard.Pending.remove(&format!("{ClientID}|{RequestID}")) {
		Flag.store(true, Ordering::Relaxed);
	}

	Ok(Value::Null)
}

/// Serves `githubCredentials:resolveClient` from the credential owner.
pub(crate) async fn ResolveClientWire(
	Arguments:&[Value],

	Environment:&MountainEnvironment,
) -> Result<Value, String> {
	let Argument = Arguments.first().cloned().unwrap_or(Value::Null);

	let Request = match AuthorizationOf(&Argument) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse(&Error)),
	};

	match ResolveAuthorization(&Request, Environment).await {
		Ok(Client) => Ok(json!([
			{
				"type": "success",
				"value": {
					"authorization": Client.Authorization,
					"apiBaseUri": Client.ApiBaseUri,
					"graphQlUri": Client.GraphQlUri,
				},
			},
			null
		])),

		Err(Error) => Ok(ErrorResponse(&Error)),
	}
}

/// Serves `githubCredentials:getToken` from the credential owner.
pub(crate) async fn GetTokenWire(
	Arguments:&[Value],

	Environment:&MountainEnvironment,
) -> Result<Value, String> {
	let Argument = Arguments.first().cloned().unwrap_or(Value::Null);

	let Request = match AuthorizationOf(&Argument) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse(&Error)),
	};

	match SessionOf(&Request, Environment).await {
		Ok(Some(Session)) => Ok(json!([
			{ "type": "success", "value": Session.AccessToken },
			null
		])),

		Ok(None) => Ok(json!([{ "type": "success", "value": null }, null])),

		Err(Error) => Ok(ErrorResponse(&Error)),
	}
}
