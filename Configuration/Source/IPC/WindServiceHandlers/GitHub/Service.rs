//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service: GitHub channel lease, credential and request owner
//!
//! ## Contract
//!
//! - `AcquireAnonymous(Arguments)`: registers one anonymous client lease for
//!   the caller-generated `clientId` (default github.com endpoints, no token);
//!   a duplicate lease is refused as a channel error; answers `null`.
//! - `AcquireClient(Arguments, Environment)`: resolves the caller's
//!   authorization context through the existing authentication owner
//!   (`Common::Authentication::ContractAuthentication::GetSessions` with
//!   `silent: true`), stores the account lease (token plus normalized
//!   REST/GraphQL endpoints) and answers the upstream `ClientResponse` tuple
//!   `[{ type: 'success', value: <resolved authorization> }, null]`; a
//!   resolution failure answers the upstream error tuple.
//! - `ReleaseClient(Arguments)` / `CancelRequest(Arguments)`: drop one lease
//!   and flag one pending request as cancelled; both answer `null`.
//! - `Request(Arguments)`: executes one `ApiRequestMessage` tuple `[envelope,
//!   bodyText]` for target `rest`, `graphql` or `rawContent` and answers the
//!   upstream `ApiResponseMessage` tuple `[success, bodyText]` or the
//!   serialized error tuple. Targets `missionControl` and `connectors` have no
//!   Land endpoint and answer a typed `validation` error instead of a fake
//!   success.
//! - `ResolveClientWire` / `GetTokenWire`: serve the `githubCredentials`
//!   channel methods from the same credential owner: `resolveClient` answers `{
//!   authorization, apiBaseUri, graphQlUri }` and `getToken` answers the
//!   session access token (or `null` when no session exists).
//! - `MUST` refuse GraphQL without a session, anonymous non-read REST requests,
//!   raw-content non-text requests and paths that escape the configured API
//!   endpoint (mechanism: `Result` with typed `Kind`).
//! - `MUST` derive endpoints from the authorization server exactly like the
//!   built-in GitHub authentication extension: github.com defaults
//!   (`https://api.github.com`, `https://api.github.com/graphql`,
//!   `https://raw.githubusercontent.com`), `*.ghe.com` cloud host
//!   (`https://api.<host>`, `.../graphql`), otherwise enterprise
//!   (`https://<host>/api/v3`, `https://<host>/api/graphql`).
//! - `MUST` serialize failures in the upstream GitHub wire error shape
//!   (`request` with optional status code, status text, GraphQL errors and
//!   response metadata, `timeout` with `requestDispatched`, `rateLimit` with
//!   `retryAfterMs`, `cancelled`) so the stock renderer provider deserializes
//!   them unchanged.
//! - `MUST` reuse the shared outbound HTTP client
//!   (`ExtensionManagement::Gallery::Transport::Client`); a `redirect:
//!   'manual'` request uses that owner's `NoRedirect` client, built from the
//!   same shared builder configuration.
//! - `MUST` answer a `redirect: 'manual'` request without following the
//!   redirect: when the response is one of 301/302/307/308 its text slot is the
//!   validated `Location` target (an https URL without credentials), a missing
//!   `Location` or invalid target is a `malformedResponse` error and a
//!   non-https or credentialed target is an `authorization` error. A GraphQL
//!   request never accepts `manual` and only accepts the `application/json`
//!   content type (mechanism: the target guard in `Execute`).
//! - `MUST` answer a raw-content download with the upstream 1 MiB byte limit: a
//!   larger body is a `responseTooLarge` error instead of a truncated or
//!   complete body (mechanism: `BoundedBody`).
//! - `MUST` decode a GraphQL response `errors` array: a non-empty array answers
//!   a `request` error carrying the `graphQLErrors`, the status code and the
//!   response metadata, with the kind chosen like the stock
//!   `getGraphQLErrorKind` (mechanism: `GraphQLErrorsOf`/`GraphQLErrorKind`).
//! - `MUST` answer the upstream `{ type: 'rateLimit', retryAfterMs }` tuple
//!   when the server-directed cooldown (`Retry-After` or an exhausted
//!   `x-ratelimit-remaining: 0` with `x-ratelimit-reset`) cannot fit the
//!   remaining caller deadline budget (mechanism: `RateLimitCooldown`).
//!
//! ## Limits
//!
//! - Leases and pending cancellation flags are process-wide; there is no
//!   per-connection isolation because Mountain has no shared-process connection
//!   context. A lease is keyed by the caller's `clientId`.
//! - Request `options.priority`/`options.noCache` and the `policy` fields
//!   (`retry`, `credential`, `sensitive`, `rateLimitResource`) are validated
//!   against the upstream closed values and otherwise ignored: the host has no
//!   request scheduler, no in-flight coalescing queue and no ETag response
//!   cache, and it never retries a request (`PolicyValidate`).
//! - `missionControl` and `connectors` endpoints are not configured; a request
//!   for them answers a typed `validation` error.
//! - Cancellation is checked before dispatch and after the response arrives,
//!   not mid-request.
//! - `GetTokenWire` answers `null` when the session is absent instead of
//!   prompting; the credential broker never opens an interactive flow, and a
//!   lease keeps the token resolved at acquisition time (no token refresh).
//! - Lease events (`onDidInvalidate`, `onDidChangeCredentials`) are not pushed:
//!   the Mountain channel dispatcher has no server-to-renderer event channel
//!   for these wires.
//! - A non-ok REST response answers the success tuple with its status and body;
//!   the stock renderer rejects an unexpected status itself instead of the host
//!   throwing a `request` error with status code and body.

/// One stored GitHub client lease.
#[derive(Clone)]
struct Lease {
	/// The resolved authorization context for an account lease, `None`
	/// anonymous.
	Authorization: Option<Value>,

	/// The session access token (empty for an anonymous lease).
	Token: String,

	/// The normalized REST API base URI.
	ApiBaseUri: String,

	/// The normalized GraphQL endpoint URI.
	GraphQlUri: String,

	/// The raw-content base URI, when the endpoint set names one.
	RawBaseUri: Option<String>,
}

/// The process-wide lease table and pending-request cancellation flags.
struct ServiceState {
	Leases: BBTreeMap<String, Lease>,

	Pending: BBTreeMap<String, Arc<AtomicBool>>,
}

/// One authorization context read from a `githubCredentials` or `acquireClient`
/// call.
struct AuthorizationRequest {
	ProviderID: String,

	SessionID: String,

	AccountID: Option<String>,

	Scopes: Vec<String>,

	AuthorizationServer: Option<String>,
}

/// One resolved account credential.
struct GatewayClient {
	Authorization: Value,

	Token: String,

	ApiBaseUri: String,

	GraphQlUri: String,

	RawBaseUri: Option<String>,
}

/// One typed GitHub request failure.
struct GatewayError {
	Message: String,

	Kind: &'static str,
}

/// One HTTP send configuration.
struct Ship {
	Url: String,

	Method: String,

	Token: Option<String>,

	Accept: Option<String>,

	Body: Option<String>,

	Deadline: Option<f64>,

	OmitBody: bool,

	ApiBase: Option<String>,

	/// Whether the shared client follows redirects for this request.
	FollowRedirects: bool,

	/// The upstream raw-content byte limit, when the response is size capped.
	MaxBytes: Option<u64>,

	/// Whether the response is a GraphQL document whose `errors` array is
	/// decoded.
	GraphQL: bool,
}

/// The process-wide GitHub service state.
fn State() -> &'static Mutex<ServiceState> {
	static Shared: OnceLock<Mutex<ServiceState>> = OnceLock::new();

	Shared.get_or_init(|| {
		Mutex::new(ServiceState {
			Leases: BBTreeMap::new(),
			Pending: BBTreeMap::new(),
		})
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
fn RequestErrorResponse(Message: &str, Kind: &str) -> Value {
	json!([
		{ "error": { "kind": Kind, "message": Message, "type": "request" }, "type": "error" },

		null
	])
}

/// Formats the upstream error response tuple for one `GatewayError`.
fn ErrorResponse(Error: &GatewayError) -> Value {
	RequestErrorResponse(&Error.Message, Error.Kind)
}

/// Formats the upstream serialized cancellation response tuple.
fn CancelledResponse() -> Value {
	json!([{ "error": { "type": "cancelled" }, "type": "error" }, null])
}

/// Formats the upstream serialized timeout response tuple.
fn TimeoutResponse(RequestDispatched: bool) -> Value {
	json!([
		{ "error": { "requestDispatched": RequestDispatched, "type": "timeout" }, "type": "error" },

		null
	])
}

/// Formats the upstream serialized rate-limit response tuple.
fn RateLimitResponse(RetryAfterMs: f64) -> Value {
	json!([
		{ "error": { "retryAfterMs": RetryAfterMs, "type": "rateLimit" }, "type": "error" },

		null
	])
}

/// The upstream byte limit for one raw-content download (1 MiB).
const RawContentByteLimit: u64 = 1024 * 1024;

/// The closed upstream GraphQL request priority values.
const PRIORITIES: &[&str] = &[
	"mutationReconciliation",
	"mutation",
	"interactive",
	"mergeGate",
	"visible",
	"background",
	"enrichment",
];

/// Formats one `request` error tuple carrying a status code, status text,
/// GraphQL error list and response metadata when present.
fn RequestFailureResponse(
	Message: &str,

	Kind: &str,

	StatusCode: Option<u16>,

	StatusText: Option<&str>,

	GraphQLErrors: Option<&Value>,

	ResponseMetadata: Option<&Value>,
) -> Value {
	let mut Error = serde_json::Map::new();

	Error.insert(String::from("type"), json!("request"));

	Error.insert(String::from("message"), json!(Message));

	Error.insert(String::from("kind"), json!(Kind));

	if let Some(StatusCode) = StatusCode {
		Error.insert(String::from("statusCode"), json!(StatusCode));
	}

	if let Some(StatusText) = StatusText {
		Error.insert(String::from("statusText"), json!(StatusText));
	}

	if let Some(GraphQLErrors) = GraphQLErrors {
		Error.insert(String::from("graphQLErrors"), GraphQLErrors.clone());
	}

	if let Some(ResponseMetadata) = ResponseMetadata {
		Error
			.insert(String::from("responseMetadata"), ResponseMetadata.clone());
	}

	json!([{ "error": Value::Object(Error), "type": "error" }, null])
}

/// Chooses the request error kind of a GraphQL error list like the stock
/// `getGraphQLErrorKind`: rate-limit types, authorization types, not-found
/// types, validation types and schema codes map to their kinds, else `server`.
fn GraphQLErrorKind(Errors: &[Value]) -> &'static str {
	let Types: Vec<String> = Errors
		.iter()
		.filter_map(|Each| FieldText(Each, "type"))
		.map(|Each| Each.to_ascii_uppercase())
		.collect();

	let Codes: Vec<String> = Errors
		.iter()
		.filter_map(|Each| {
			Each.get("extensions")
				.and_then(|Extensions| FieldText(Extensions, "code"))
		})
		.map(|Each| Each.to_ascii_uppercase())
		.collect();

	let Has = |Wanted: &str| Types.iter().any(|Each| Each == Wanted);

	if Has("RATE_LIMIT") || Has("RATE_LIMITED") {
		return "rateLimit";
	}

	if Has("FORBIDDEN") || Has("UNAUTHORIZED") {
		return "authorization";
	}

	if Types.iter().any(|Each| Each.contains("NOT_FOUND")) {
		return "notFound";
	}

	if Types.iter().any(|Each| Each.contains("VALIDATION")) {
		return "schema";
	}

	if Codes.iter().any(|Each| {
		matches!(
			Each.as_str(),
			"UNDEFINEDFIELD" | "ARGUMENTNOTACCEPTED" | "VARIABLEMISMATCH"
		)
	}) {
		return "schema";
	}

	"server"
}

/// Reads the non-empty `errors` array of a GraphQL response body, with the
/// upstream `GitHub GraphQL request failed: ...` message and the chosen kind.
fn GraphQLErrorsOf(Body: &str) -> Option<(String, &'static str, Value)> {
	let Ok(Parsed) = serde_json::from_str::<Value>(Body) else {
		return None;
	};

	let Errors: Vec<Value> = Parsed
		.get("errors")?
		.as_array()?
		.iter()
		.filter(|Each| Each.is_object())
		.cloned()
		.collect();

	if Errors.is_empty() {
		return None;
	}

	let Summary = Errors
		.iter()
		.map(|Each| {
			FieldText(Each, "message")
				.or_else(|| FieldText(Each, "type"))
				.unwrap_or("unknown error")
		})
		.collect::<Vec<&str>>()
		.join("; ");

	Some((
		format!("GitHub GraphQL request failed: {Summary}"),
		GraphQLErrorKind(&Errors),
		Value::Array(Errors),
	))
}

/// Validates the request `options` and `policy` fields against the upstream
/// closed values; the host has no scheduler, cache or retry, so nothing else
/// depends on them.
fn PolicyValidate(Request: &Value) -> Result<(), GatewayError> {
	let Invalid =
		|Message: String| GatewayError { Message, Kind: "validation" };

	if let Some(Options) = Request.get("options").filter(|Each| !Each.is_null())
	{
		if let Some(Priority) = FieldText(Options, "priority") {
			if !PRIORITIES.contains(&Priority) {
				return Err(Invalid(String::from(
					"GitHub request priority is not a supported scheduling lane",
				)));
			}
		}
	}

	if let Some(Policy) = Request.get("policy").filter(|Each| !Each.is_null()) {
		if let Some(Retry) = Policy.get("retry") {
			if Retry != &json!(false) && !Retry.is_null() {
				return Err(Invalid(String::from(
					"GitHub request retry policy only accepts false",
				)));
			}
		}

		if let Some(Resource) =
			Policy.get("rateLimitResource").filter(|Each| !Each.is_null())
		{
			if Resource != &json!("agents:sandbox") {
				return Err(Invalid(String::from(
					"GitHub request rate-limit resource is not supported",
				)));
			}
		}
	}

	Ok(())
}

/// Resolves one `redirect: 'manual'` Location header against the request URL;
/// a missing header or an invalid target is `malformedResponse`, a non-https or
/// credentialed target is `authorization`.
fn ManualRedirectTarget(
	Location: Option<&str>,

	RequestUrl: &str,
) -> Result<String, (String, &'static str)> {
	let Some(Location) = Location.filter(|Each| !Each.trim().is_empty()) else {
		return Err((
			String::from("GitHub API redirect was missing a Location header"),
			"malformedResponse",
		));
	};

	let Base = Url::parse(RequestUrl).map_err(|_| {
		(
			String::from("GitHub API redirect used an invalid target"),
			"malformedResponse",
		)
	})?;

	let Target = Url::parse(Location)
		.or_else(|_| Base.join(Location))
		.map_err(|_| {
			(
				String::from("GitHub API redirect used an invalid target"),
				"malformedResponse",
			)
		})?;

	if Target.scheme() != "https"
		|| !Target.username().is_empty()
		|| Target.password().is_some()
	{
		return Err((
			String::from("GitHub API redirect used an unsafe target"),
			"authorization",
		));
	}

	Ok(Target.to_string())
}

/// Reads a response body up to `Maximum` bytes; a larger body is reported as
/// `None` so the caller answers `responseTooLarge` instead of a truncated body.
async fn BoundedBody(
	Response: reqwest::Response,

	Maximum: u64,
) -> Result<Option<String>, String> {
	let mut Buffer: Vec<u8> = Vec::new();

	let mut Response = Response;

	loop {
		match Response.chunk().await {
			Ok(Some(Chunk)) => {
				if Buffer.len() as u64 + Chunk.len() as u64 > Maximum {
					return Ok(None);
				}

				Buffer.extend_from_slice(&Chunk);
			},

			Ok(None) => break,

			Err(Error) => return Err(Error.to_string()),
		}
	}

	String::from_utf8(Buffer)
		.map(Some)
		.map_err(|_| String::from("GitHub response body is not valid UTF-8"))
}

/// Computes the server-directed cooldown in milliseconds from the rate-limit
/// headers, when the response names one: `Retry-After` seconds, or an exhausted
/// `x-ratelimit-remaining: 0` with the `x-ratelimit-reset` epoch second.
fn RateLimitCooldown(
	RetryAfterSeconds: Option<u64>,

	Remaining: Option<&str>,

	Reset: Option<&str>,

	NowMs: f64,
) -> Option<f64> {
	if let Some(Seconds) = RetryAfterSeconds {
		return Some(Seconds as f64 * 1000.0);
	}

	if Remaining.map(|Each| Each.trim()) == Some("0") {
		let ResetSeconds = Reset?.trim().parse::<f64>().ok()?;

		return Some((ResetSeconds * 1000.0 - NowMs).max(0.0));
	}

	None
}

/// The current Unix time in milliseconds.
fn NowMilliseconds() -> f64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_millis() as f64)
		.unwrap_or(0.0)
}

/// Returns the string field `Key` of a JSON object, when present and a string.
fn FieldText<'a>(Object: &'a Value, Key: &str) -> Option<&'a str> {
	Object.get(Key).and_then(Value::as_str)
}

/// Reads the caller-generated `clientId` of request arguments.
fn ClientIDOf(Arguments: &[Value], Wire: &str) -> Result<String, String> {
	Arguments
		.first()
		.and_then(|Each| FieldText(Each, "clientId"))
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| format!("{Wire}: missing clientId"))
}

/// Reads one authorization context, refusing a missing provider or session id.
fn AuthorizationOf(
	Value: &Value,
) -> Result<AuthorizationRequest, GatewayError> {
	let ProviderID = FieldText(Value, "providerId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			GatewayError {
				Message: String::from(
					"GitHub authorization context is missing providerId",
				),

				Kind: "validation",
			}
		})?;

	let SessionID = FieldText(Value, "sessionId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			GatewayError {
				Message: String::from(
					"GitHub authorization context is missing sessionId",
				),

				Kind: "validation",
			}
		})?;

	let Scopes: Vec<String> = Value
		.get("scopes")
		.and_then(Value::as_array)
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	Ok(AuthorizationRequest {
		ProviderID,

		SessionID,

		AccountID: FieldText(Value, "accountId").map(str::to_string),

		Scopes,

		AuthorizationServer: FieldText(Value, "authorizationServer")
			.map(str::to_string),
	})
}

/// Whether every requested scope is granted by the session (case-insensitive).
fn ScopesMatch(Granted: &[String], Requested: &[String]) -> bool {
	Requested.iter().all(|Wanted| {
		Granted.iter().any(|Each| Each.eq_ignore_ascii_case(Wanted))
	})
}

/// Normalizes one trusted HTTPS API base URI (no credentials, query or
/// fragment).
fn NormalizeReadApiBase(Text: &str) -> Result<String, GatewayError> {
	let Invalid = || {
		GatewayError {
			Message: String::from("Invalid GitHub read API endpoint"),

			Kind: "validation",
		}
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

/// Derives the GitHub endpoints for an optional enterprise authorization
/// server.
fn DeriveEndpoints(
	AuthorizationServer: Option<&str>,
) -> Result<(String, String, Option<String>), GatewayError> {
	let DotCom = || {
		(
			String::from("https://api.github.com"),
			String::from("https://api.github.com/graphql"),
			Some(String::from("https://raw.githubusercontent.com")),
		)
	};

	let Some(Server) = AuthorizationServer.filter(|Each| !Each.is_empty())
	else {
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
) -> Result<Option<Common::Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession>, GatewayError>{
	let Sessions = Environment
		.GetSessions(
			Request.ProviderID.clone(),
			Request.Scopes.clone(),
			Some(json!({ "silent": true })),
		)
		.await
		.map_err(|Error| {
			GatewayError {
				Message: format!("GitHub session lookup failed: {Error}"),

				Kind: "authentication",
			}
		})?;

	Ok(Sessions.into_iter().find(|Each| Each.ID == Request.SessionID))
}

/// Resolves one authorization context into a client lease credential.
async fn ResolveAuthorization(
	Request: &AuthorizationRequest,

	Environment: &MountainEnvironment,
) -> Result<GatewayClient, GatewayError> {
	let Some(Session) = SessionOf(Request, Environment).await? else {
		return Err(GatewayError {
			Message: String::from("GitHub session is not available"),

			Kind: "authentication",
		});
	};

	if let Some(AccountID) = &Request.AccountID {
		if &Session.Account.ID != AccountID {
			return Err(GatewayError {
				Message: String::from(
					"GitHub credential callback returned a different grant",
				),

				Kind: "authentication",
			});
		}
	}

	if !ScopesMatch(&Session.Scopes, &Request.Scopes)
		|| Session.AccessToken.is_empty()
	{
		return Err(GatewayError {
			Message: String::from(
				"GitHub credential callback returned a different grant",
			),

			Kind: "authentication",
		});
	}

	let (ApiBase, GraphQl, RawBase) =
		DeriveEndpoints(Request.AuthorizationServer.as_deref())?;

	let ApiBaseUri = NormalizeReadApiBase(&ApiBase)?;

	let GraphQlUri = NormalizeReadApiBase(&GraphQl)?;

	let ApiUrl = Url::parse(&ApiBaseUri).map_err(|_| {
		GatewayError {
			Message: String::from("Invalid GitHub read API endpoint"),

			Kind: "validation",
		}
	})?;

	let GraphUrl = Url::parse(&GraphQlUri).map_err(|_| {
		GatewayError {
			Message: String::from("Invalid GitHub read API endpoint"),

			Kind: "validation",
		}
	})?;

	if ApiUrl.scheme() != GraphUrl.scheme()
		|| ApiUrl.host_str() != GraphUrl.host_str()
		|| ApiUrl.port_or_known_default() != GraphUrl.port_or_known_default()
	{
		return Err(GatewayError {
			Message: String::from(
				"GitHub credential callback returned mismatched endpoints",
			),

			Kind: "validation",
		});
	}

	let mut Authorization = json!({
		"accountId": Session.Account.ID,
		"providerId": Request.ProviderID,
		"scopes": Request.Scopes,
		"sessionId": Request.SessionID,
	});

	if let Some(Server) = &Request.AuthorizationServer {
		if let Value::Object(Object) = &mut Authorization {
			Object.insert(String::from("authorizationServer"), json!(Server));
		}
	}

	Ok(GatewayClient {
		Authorization,

		Token: Session.AccessToken,

		ApiBaseUri,

		GraphQlUri,

		RawBaseUri: RawBase,
	})
}

/// Registers one anonymous client lease (`github:acquireAnonymousClient`).
pub(crate) fn AcquireAnonymous(Arguments: &[Value]) -> Result<Value, String> {
	let ClientID = ClientIDOf(Arguments, "github:acquireAnonymousClient")?;

	let mut Guard = Locked();

	if Guard.Leases.contains_key(&ClientID) {
		return Err(String::from("GitHub client lease already exists"));
	}

	Guard.Leases.insert(
		ClientID,
		Lease {
			Authorization: None,

			Token: String::new(),

			ApiBaseUri: String::from("https://api.github.com"),

			GraphQlUri: String::from("https://api.github.com/graphql"),

			RawBaseUri: Some(String::from("https://raw.githubusercontent.com")),
		},
	);

	Ok(Value::Null)
}

/// Registers one account client lease (`github:acquireClient`).
pub(crate) async fn AcquireClient(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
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
						Authorization: Some(Client.Authorization.clone()),

						Token: Client.Token,

						ApiBaseUri: Client.ApiBaseUri,

						GraphQlUri: Client.GraphQlUri,

						RawBaseUri: Client.RawBaseUri,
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
pub(crate) fn ReleaseClient(Arguments: &[Value]) -> Result<Value, String> {
	let ClientID = ClientIDOf(Arguments, "github:releaseClient")?;

	let mut Guard = Locked();

	Guard.Leases.remove(&ClientID);

	Ok(Value::Null)
}

/// Flags one pending request as cancelled (`github:cancelRequest`).
pub(crate) fn CancelRequest(Arguments: &[Value]) -> Result<Value, String> {
	let Object = Arguments
		.first()
		.ok_or_else(|| String::from("github:cancelRequest: missing request"))?;

	let ClientID = FieldText(Object, "clientId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			String::from("github:cancelRequest: missing clientId")
		})?;

	let RequestID = FieldText(Object, "requestId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			String::from("github:cancelRequest: missing requestId")
		})?;

	let mut Guard = Locked();

	if let Some(Flag) = Guard.Pending.remove(&format!("{ClientID}|{RequestID}"))
	{
		Flag.store(true, Ordering::Relaxed);
	}

	Ok(Value::Null)
}

/// Serves `githubCredentials:resolveClient` from the credential owner.
pub(crate) async fn ResolveClientWire(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	let Argument = Arguments.first().cloned().unwrap_or(Value::Null);

	let Request = match AuthorizationOf(&Argument) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse(&Error)),
	};

	match ResolveAuthorization(&Request, Environment).await {
		Ok(Client) => {
			Ok(json!([
				{
					"type": "success",
					"value": {
						"apiBaseUri": Client.ApiBaseUri,
						"authorization": Client.Authorization,
						"graphQlUri": Client.GraphQlUri,
					},
				},

				null
			]))
		},

		Err(Error) => Ok(ErrorResponse(&Error)),
	}
}

/// Serves `githubCredentials:getToken` from the credential owner.
pub(crate) async fn GetTokenWire(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	let Argument = Arguments.first().cloned().unwrap_or(Value::Null);

	let Request = match AuthorizationOf(&Argument) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse(&Error)),
	};

	match SessionOf(&Request, Environment).await {
		Ok(Some(Session)) => {
			Ok(json!([
				{ "type": "success", "value": Session.AccessToken },

				null
			]))
		},

		Ok(None) => Ok(json!([{ "type": "success", "value": null }, null])),

		Err(Error) => Ok(ErrorResponse(&Error)),
	}
}

/// Executes one `github:request` message (`[envelope, bodyText]`).
pub(crate) async fn Request(Arguments: &[Value]) -> Result<Value, String> {
	let Message = Arguments.first().ok_or_else(|| {
		String::from("github:request: missing request message")
	})?;

	let Envelope = Message.get(0).ok_or_else(|| {
		String::from("github:request: missing request envelope")
	})?;

	let ClientID = FieldText(Envelope, "clientId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| String::from("github:request: missing clientId"))?;

	let Target = FieldText(Envelope, "target").unwrap_or_default().to_string();

	let Payload = Envelope
		.get("request")
		.cloned()
		.ok_or_else(|| String::from("github:request: missing request"))?;

	let RequestID = FieldText(Envelope, "requestId").map(str::to_string);

	let BodyText = Message.get(1).and_then(Value::as_str);

	let PendingKey =
		RequestID.as_ref().map(|Each| format!("{ClientID}|{Each}"));

	let Flag = Arc::new(AtomicBool::new(false));

	if let Some(Key) = &PendingKey {
		let mut Guard = Locked();

		if Guard.Pending.contains_key(Key) {
			return Ok(RequestErrorResponse(
				"GitHub request is already in progress",
				"validation",
			));
		}

		Guard.Pending.insert(Key.clone(), Flag.clone());
	}

	let Outcome = Execute(&ClientID, &Target, &Payload, BodyText, &Flag).await;

	if let Some(Key) = &PendingKey {
		let mut Guard = Locked();

		if Guard
			.Pending
			.get(Key)
			.map(|Existing| Arc::ptr_eq(Existing, &Flag))
			.unwrap_or(false)
		{
			Guard.Pending.remove(Key);
		}
	}

	Ok(Outcome)
}

/// Dispatches one GitHub API request for the lease named by `ClientID`.
async fn Execute(
	ClientID: &str,

	Target: &str,

	Request: &Value,

	BodyText: Option<&str>,

	Flag: &Arc<AtomicBool>,
) -> Value {
	if Flag.load(Ordering::Relaxed) {
		return CancelledResponse();
	}

	let Lease = { Locked().Leases.get(ClientID).cloned() };

	let Some(Lease) = Lease else {
		return RequestErrorResponse(
			"GitHub client lease is not available for this connection",
			"authorization",
		);
	};

	let Method =
		FieldText(Request, "method").unwrap_or("GET").to_ascii_uppercase();

	if !matches!(
		Method.as_str(),
		"HEAD" | "GET" | "POST" | "PUT" | "PATCH" | "DELETE"
	) {
		return RequestErrorResponse(
			"Unsupported GitHub request method",
			"validation",
		);
	}

	let Read = Method == "GET" || Method == "HEAD";

	if BodyText.is_some() && Read {
		return RequestErrorResponse(
			"GitHub request body must be serialized JSON on a non-read operation",
			"validation",
		);
	}

	let Path = FieldText(Request, "path").unwrap_or_default();

	let Authentication = FieldText(Request, "authentication");

	let ResponseBody = FieldText(Request, "responseBody");

	let Manual = FieldText(Request, "redirect") == Some("manual");

	if let Err(Error) = PolicyValidate(Request) {
		return ErrorResponse(&Error);
	}

	let Deadline = Request
		.get("options")
		.and_then(|Each| Each.get("deadline"))
		.and_then(Value::as_f64);

	match Target {
		"rawContent" => {
			if Method != "GET" || ResponseBody != Some("text") || Manual {
				return RequestErrorResponse(
					"GitHub raw content only supports text downloads",
					"validation",
				);
			}

			if Authentication == Some("required") {
				return RequestErrorResponse(
					"GitHub raw content downloads must be anonymous",
					"authentication",
				);
			}

			let Some(RawBase) = &Lease.RawBaseUri else {
				return RequestErrorResponse(
					"The requested API endpoint is not configured for this client",
					"validation",
				);
			};

			let Some(Url) = RawContentUrl(RawBase, Path) else {
				return RequestErrorResponse(
					"GitHub raw content requires an immutable commit path",
					"validation",
				);
			};

			RootSend(
				Ship {
					Url,

					Method,

					Token: None,

					Accept: None,

					Body: None,

					Deadline,

					OmitBody: false,

					ApiBase: None,

					FollowRedirects: true,

					MaxBytes: Some(RawContentByteLimit),

					GraphQL: false,
				},
				Flag,
			)
			.await
		},

		"graphql" => {
			let AcceptInvalid = FieldText(Request, "accept")
				.is_some_and(|Each| Each != "application/json");

			if Method != "POST"
				|| Path != "/"
				|| Manual
				|| AcceptInvalid
				|| (ResponseBody.is_some() && ResponseBody != Some("json"))
				|| BodyText.map(str::is_empty).unwrap_or(true)
			{
				return RequestErrorResponse(
					"GitHub GraphQL requires a JSON POST to its fixed endpoint",
					"validation",
				);
			}

			if Lease.Authorization.is_none() {
				return RequestErrorResponse(
					"GitHub GraphQL requests require an authenticated client",
					"authentication",
				);
			}

			RootSend(
				Ship {
					Url: Lease.GraphQlUri.clone(),

					Method,

					Token: Some(Lease.Token.clone()),

					Accept: Some(String::from("application/json")),

					Body: BodyText.map(str::to_string),

					Deadline,

					OmitBody: false,

					ApiBase: None,

					FollowRedirects: true,

					MaxBytes: None,

					GraphQL: true,
				},
				Flag,
			)
			.await
		},

		"rest" => {
			let Token = match &Lease.Authorization {
				Some(_) => Some(Lease.Token.clone()),

				None => {
					if !Read || Authentication == Some("required") {
						return RequestErrorResponse(
							"GitHub authentication is required",
							"authentication",
						);
					}

					None
				},
			};

			let Url = match ReadUrl(&Lease.ApiBaseUri, Path) {
				Ok(Url) => Url,

				Err(Message) => {
					return RequestErrorResponse(Message, "validation");
				},
			};

			let Accept = FieldText(Request, "accept")
				.unwrap_or("application/vnd.github+json")
				.to_string();

			RootSend(
				Ship {
					Url,

					Method,

					Token,

					Accept: Some(Accept),

					Body: BodyText.map(str::to_string),

					Deadline,

					OmitBody: ResponseBody == Some("none") || Manual,

					ApiBase: Some(Lease.ApiBaseUri.clone()),

					FollowRedirects: !Manual,

					MaxBytes: None,

					GraphQL: false,
				},
				Flag,
			)
			.await
		},

		_ => {
			RequestErrorResponse(
				"The requested API endpoint is not configured for this client",
				"validation",
			)
		},
	}
}

/// Sends one GitHub request and serializes status, body and metadata.
async fn RootSend(Settings: Ship, Flag: &Arc<AtomicBool>) -> Value {
	let Response = match Ship(&Settings, Flag).await {
		Ok(Response) => Response,

		Err(Response) => return Response,
	};

	let Status = Response.status().as_u16();

	let RequestID = Response
		.headers()
		.get("x-github-request-id")
		.and_then(|Each| Each.to_str().ok())
		.and_then(ValidRequestID);

	let ServerDate = Response
		.headers()
		.get(reqwest::header::DATE)
		.and_then(|Each| Each.to_str().ok())
		.map(str::to_string);

	let RetryAfter = Response
		.headers()
		.get(reqwest::header::RETRY_AFTER)
		.and_then(|Each| Each.to_str().ok())
		.and_then(|Each| Each.trim().parse::<u64>().ok());

	let Remaining = Response
		.headers()
		.get("x-ratelimit-remaining")
		.and_then(|Each| Each.to_str().ok())
		.map(str::to_string);

	let Reset = Response
		.headers()
		.get("x-ratelimit-reset")
		.and_then(|Each| Each.to_str().ok())
		.map(str::to_string);

	let NextPath = Settings.ApiBase.as_deref().map(|Base| {
		NextPagePath(
			Base,
			&Settings.Url,
			Response
				.headers()
				.get(reqwest::header::LINK)
				.and_then(|Each| Each.to_str().ok()),
		)
	});

	let Now = NowMilliseconds();

	if !Settings.FollowRedirects && matches!(Status, 301 | 302 | 307 | 308) {
		let Location = Response
			.headers()
			.get(reqwest::header::LOCATION)
			.and_then(|Each| Each.to_str().ok())
			.map(str::to_string);

		return match ManualRedirectTarget(Location.as_deref(), &Settings.Url) {
			Ok(Target) => {
				if Flag.load(Ordering::Relaxed) {
					return CancelledResponse();
				}

				let mut Success = serde_json::Map::new();

				Success.insert(String::from("type"), json!("success"));

				Success.insert(String::from("status"), json!(Status));

				json!([Value::Object(Success), json!(Target)])
			},

			Err((Message, Kind)) => {
				RequestFailureResponse(
					&Message,
					Kind,
					Some(Status),
					None,
					None,
					None,
				)
			},
		};
	}

	let Body = match Settings.OmitBody {
		true => None,

		false => {
			match Settings.MaxBytes {
				Some(Maximum) => {
					match BoundedBody(Response, Maximum).await {
						Ok(Some(Text)) => Some(Text),

						Ok(None) => {
							return RequestFailureResponse(
								"GitHub repository file exceeded its byte limit.",
								"responseTooLarge",
								None,
								None,
								None,
								None,
							);
						},

						Err(Message) => {
							return RequestErrorResponse(&Message, "network");
						},
					}
				},

				None => {
					match Response.text().await {
						Ok(Text) => Some(Text),

						Err(Error) => {
							return RequestErrorResponse(
								&Error.to_string(),
								"network",
							);
						},
					}
				},
			}
		},
	};

	if Flag.load(Ordering::Relaxed) {
		return CancelledResponse();
	}

	let mut ResponseMetadata = serde_json::Map::new();

	if let Some(Each) = &RequestID {
		ResponseMetadata.insert(String::from("requestId"), json!(Each));
	}

	if let Some(Each) = &ServerDate {
		ResponseMetadata.insert(String::from("serverDate"), json!(Each));
	}

	if let Some(Each) = RetryAfter {
		ResponseMetadata.insert(String::from("retryAfterSeconds"), json!(Each));
	}

	if let Some(Body) = &Body {
		if Settings.GraphQL {
			if let Some((Message, Kind, Errors)) = GraphQLErrorsOf(Body) {
				let Metadata = match ResponseMetadata.is_empty() {
					true => None,

					false => Some(Value::Object(ResponseMetadata.clone())),
				};

				return RequestFailureResponse(
					&Message,
					Kind,
					Some(Status),
					None,
					Some(&Errors),
					Metadata.as_ref(),
				);
			}
		}
	}

	if let (Some(Deadline), Some(Cooldown)) = (
		Settings.Deadline,
		RateLimitCooldown(
			RetryAfter,
			Remaining.as_deref(),
			Reset.as_deref(),
			Now,
		),
	) {
		if Cooldown > 0.0 && Deadline - Now < Cooldown {
			return RateLimitResponse(Cooldown);
		}
	}

	let mut Metadata = serde_json::Map::new();

	if let Some(Each) = RequestID {
		Metadata.insert(String::from("requestId"), json!(Each));
	}

	if let Some(Each) = ServerDate {
		Metadata.insert(String::from("serverDate"), json!(Each));
	}

	if let Some(Each) = RetryAfter {
		Metadata.insert(String::from("retryAfterSeconds"), json!(Each));
	}

	if let Some(Each) = NextPath {
		match Each {
			Some(Path) => {
				Metadata.insert(String::from("nextPath"), json!(Path));
			},

			None => {
				Metadata.insert(String::from("nextPath"), Value::Null);
			},
		}
	}

	let mut Success = serde_json::Map::new();

	Success.insert(String::from("type"), json!("success"));

	Success.insert(String::from("status"), json!(Status));

	if !Metadata.is_empty() {
		Success.insert(String::from("metadata"), Value::Object(Metadata));
	}

	json!([Value::Object(Success), Body])
}

/// Sends one HTTP request with the shared outbound client and serialized
/// failures.
async fn Ship(
	Settings: &Ship,

	Flag: &Arc<AtomicBool>,
) -> Result<reqwest::Response, Value> {
	if Flag.load(Ordering::Relaxed) {
		return Err(CancelledResponse());
	}

	let Client = match Settings.FollowRedirects {
		true => crate::ExtensionManagement::Gallery::Transport::Client::Fn(),

		false => {
			crate::ExtensionManagement::Gallery::Transport::Client::NoRedirect()
		},
	}
	.map_err(|Error| RequestErrorResponse(&Error, "network"))?;

	let Method = match Settings.Method.as_str() {
		"HEAD" => reqwest::Method::HEAD,

		"POST" => reqwest::Method::POST,

		"PUT" => reqwest::Method::PUT,

		"PATCH" => reqwest::Method::PATCH,

		"DELETE" => reqwest::Method::DELETE,

		_ => reqwest::Method::GET,
	};

	let mut Builder = Client.request(Method, &Settings.Url);

	if let Some(Accept) = &Settings.Accept {
		Builder = Builder.header(reqwest::header::ACCEPT, Accept);
	}

	if let Some(Token) = &Settings.Token {
		Builder = Builder
			.header(reqwest::header::AUTHORIZATION, format!("Bearer {Token}"));
	}

	if let Some(Body) = &Settings.Body {
		Builder = Builder
			.header(reqwest::header::CONTENT_TYPE, "application/json")
			.body(Body.clone());
	}

	if let Some(Deadline) = Settings.Deadline {
		let Now = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_millis() as f64)
			.unwrap_or(0.0);

		let Remaining = Deadline - Now;

		if Remaining <= 0.0 {
			return Err(TimeoutResponse(false));
		}

		Builder = Builder
			.timeout(std::time::Duration::from_millis(Remaining as u64 + 1));
	}

	match Builder.send().await {
		Ok(Response) => Ok(Response),

		Err(Error) => {
			match Error.is_timeout() {
				true => Err(TimeoutResponse(true)),

				false => {
					Err(RequestErrorResponse(&Error.to_string(), "network"))
				},
			}
		},
	}
}

/// Whether a request path carries a forbidden character.
fn PathUnsafe(Path: &str) -> bool {
	Path.chars().any(|Each| matches!(Each, '\\' | '\r' | '\n' | '#'))
}

/// Resolves one REST read URL, refusing a path that escapes the API endpoint.
fn ReadUrl(ApiBase: &str, Path: &str) -> Result<String, &'static str> {
	if !Path.starts_with('/') || Path.starts_with("//") || PathUnsafe(Path) {
		return Err("GitHub reads require an API-relative path");
	}

	let Base =
		Url::parse(ApiBase).map_err(|_| "Invalid GitHub read API endpoint")?;

	let Joined = Url::parse(&format!("{ApiBase}{Path}"))
		.map_err(|_| "GitHub reads require an API-relative path")?;

	if Joined.scheme() != Base.scheme()
		|| Joined.host_str() != Base.host_str()
		|| Joined.port_or_known_default() != Base.port_or_known_default()
	{
		return Err("GitHub read escaped its API endpoint");
	}

	let Prefix = format!("{}/", Base.path().trim_end_matches('/'));

	if !Joined.path().starts_with(&Prefix)
		|| !Joined.username().is_empty()
		|| Joined.password().is_some()
		|| Joined.fragment().is_some()
	{
		return Err("GitHub read escaped its API endpoint");
	}

	Ok(Joined.to_string())
}

/// Resolves one raw-content URL for an immutable commit path.
fn RawContentUrl(RawBase: &str, Path: &str) -> Option<String> {
	if !Path.starts_with('/')
		|| Path.starts_with("//")
		|| PathUnsafe(Path)
		|| Path.contains('?')
	{
		return None;
	}

	let Segments: Vec<&str> = Path[1..].split('/').collect();

	if Segments.len() < 4 {
		return None;
	}

	let Commit = Segments[2];

	if !(Commit.len() == 40 || Commit.len() == 64) {
		return None;
	}

	if !Commit
		.chars()
		.all(|Each| Each.is_ascii_digit() || matches!(Each, 'a'..='f'))
	{
		return None;
	}

	Some(format!("{RawBase}{Path}"))
}

/// Accepts one GitHub request identifier in the upstream header format.
fn ValidRequestID(Value: &str) -> Option<String> {
	if Value.len() > 128 {
		return None;
	}

	let Parts: Vec<&str> = Value.split(':').collect();

	if Parts.len() != 5 {
		return None;
	}

	for Part in &Parts {
		if Part.is_empty()
			|| Part.len() > 16
			|| !Part.chars().all(|Each| Each.is_ascii_hexdigit())
		{
			return None;
		}
	}

	Some(Value.to_string())
}

/// Reads `rel="next"` from a Link header value.
fn NextLinkOf(Link: &str) -> Option<String> {
	for Part in Link.split(',') {
		let Trimmed = Part.trim();

		let Some(Close) = Trimmed.strip_prefix('<') else {
			continue;
		};

		let Some((Url, Rest)) = Close.split_once('>') else {
			continue;
		};

		let Rel = Rest.split(';').find_map(|Each| {
			let Each = Each.trim();

			let Value = Each.strip_prefix("rel=")?;

			Some(Value.trim_matches('"').trim_matches('\'').to_string())
		});

		let Some(Rel) = Rel else {
			continue;
		};

		if Rel.split_whitespace().any(|Each| Each == "next") {
			return Some(Url.to_string());
		}
	}

	None
}

/// Resolves the API-relative next page path from a Link header.
fn NextPagePath(
	ApiBase: &str,

	_ResponseUrl: &str,

	Link: Option<&str>,
) -> Option<Option<String>> {
	let Link = Link?;

	let Some(Next) = NextLinkOf(Link) else {
		return match Link.to_ascii_lowercase().contains("next") {
			true => Some(None),

			false => None,
		};
	};

	let Base = Url::parse(ApiBase).ok()?;

	let Target = Url::parse(&Next).or_else(|_| Base.join(&Next)).ok()?;

	let Prefix = format!("{}/", Base.path().trim_end_matches('/'));

	let Escapes = Target.scheme() != Base.scheme()
		|| Target.host_str() != Base.host_str()
		|| Target.port_or_known_default() != Base.port_or_known_default()
		|| !Target.path().starts_with(&Prefix)
		|| !Target.username().is_empty()
		|| Target.password().is_some()
		|| Target.fragment().is_some()
		|| PathUnsafe(&Next);

	if Escapes {
		return Some(None);
	}

	let Tail = &Target.path()[Prefix.len()..];

	let Query =
		Target.query().map(|Each| format!("?{Each}")).unwrap_or_default();

	Some(Some(format!("/{Tail}{Query}")))
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::{
		DeriveEndpoints,
		GraphQLErrorKind,
		GraphQLErrorsOf,
		ManualRedirectTarget,
		NextLinkOf,
		NextPagePath,
		PolicyValidate,
		RateLimitCooldown,
		RawContentUrl,
		ScopesMatch,
		ValidRequestID,
	};

	#[test]
	fn Endpoints_Follow_The_Enterprise_Rules() {
		let (Api, GraphQl, Raw) = DeriveEndpoints(None).expect("defaults");

		assert_eq!(Api, "https://api.github.com");

		assert_eq!(GraphQl, "https://api.github.com/graphql");

		assert!(Raw.is_some());

		let (Api, GraphQl, Raw) =
			DeriveEndpoints(Some("https://acme.ghe.com")).expect("cloud");

		assert_eq!(Api, "https://api.acme.ghe.com");

		assert_eq!(GraphQl, "https://api.acme.ghe.com/graphql");

		assert!(Raw.is_none());

		let (Api, GraphQl, _) =
			DeriveEndpoints(Some("https://ghe.example.com")).expect("on-prem");

		assert_eq!(Api, "https://ghe.example.com/api/v3");

		assert_eq!(GraphQl, "https://ghe.example.com/api/graphql");
	}

	#[test]
	fn Raw_Content_Requires_An_Immutable_Commit_Path() {
		let Commit = "0123456789abcdef0123456789abcdef01234567";

		assert_eq!(
			RawContentUrl(
				"https://raw.githubusercontent.com",
				&format!("/o/r/{Commit}/a.txt")
			),
			Some(format!(
				"https://raw.githubusercontent.com/o/r/{Commit}/a.txt"
			))
		);

		assert!(
			RawContentUrl(
				"https://raw.githubusercontent.com",
				"/o/r/main/a.txt"
			)
			.is_none()
		);

		assert!(
			RawContentUrl(
				"https://raw.githubusercontent.com",
				"/o/r/abc/a.txt"
			)
			.is_none()
		);
	}

	#[test]
	fn Link_Parsing_Reads_Next_Page_Path() {
		let Link = "<https://api.github.com/repositories/1/issues?page=2>; rel=\"next\", <https://api.github.com/repositories/1/issues?page=5>; rel=\"last\"";

		assert_eq!(
			NextLinkOf(Link).as_deref(),
			Some("https://api.github.com/repositories/1/issues?page=2")
		);

		assert_eq!(
			NextPagePath(
				"https://api.github.com",
				"https://api.github.com/repositories/1/issues",
				Some(Link)
			),
			Some(Some(String::from("/repositories/1/issues?page=2")))
		);

		assert_eq!(
			NextPagePath(
				"https://api.github.com",
				"https://api.github.com/repositories/1/issues",
				Some("<https://evil.example/next>; rel=\"next\"")
			),
			Some(None)
		);

		assert_eq!(
			NextPagePath(
				"https://api.github.com",
				"https://api.github.com/repositories/1/issues",
				None
			),
			None
		);
	}

	#[test]
	fn Request_ID_Validation_Matches_The_Header_Format() {
		assert_eq!(
			ValidRequestID("1234ABCD:1:2:3:4"),
			Some(String::from("1234ABCD:1:2:3:4"))
		);

		assert!(ValidRequestID("1234:1:2").is_none());

		assert!(ValidRequestID("zz:1:2:3:4").is_none());
	}

	#[test]
	fn Scopes_Match_Case_Insensitively() {
		assert!(ScopesMatch(&[String::from("repo")], &[String::from("REPO")]));

		assert!(!ScopesMatch(&[String::from("repo")], &[String::from("gist")]));
	}

	#[test]
	fn GraphQL_Errors_Decode_With_The_Stock_Kinds() {
		assert_eq!(
			GraphQLErrorKind(&[json!({ "type": "RATE_LIMITED" })]),
			"rateLimit"
		);

		assert_eq!(
			GraphQLErrorKind(&[json!({ "type": "FORBIDDEN" })]),
			"authorization"
		);

		assert_eq!(
			GraphQLErrorKind(&[json!({ "type": "NOT_FOUND" })]),
			"notFound"
		);

		assert_eq!(
			GraphQLErrorKind(&[
				json!({ "extensions": { "code": "VARIABLEMISMATCH" } })
			]),
			"schema"
		);

		assert_eq!(GraphQLErrorKind(&[json!({ "message": "boom" })]), "server");

		let Body = json!({
			"data": null,
			"errors": [{ "message": "first", "type": "FORBIDDEN" }, { "message": "second" }],
		})
		.to_string();

		let (Message, Kind, Errors) =
			GraphQLErrorsOf(&Body).expect("errors decoded");

		assert_eq!(Kind, "authorization");

		assert_eq!(Message, "GitHub GraphQL request failed: first; second");

		assert_eq!(Errors.as_array().map(Vec::len), Some(2));

		assert!(
			GraphQLErrorsOf(&json!({ "data": { "x": 1 } }).to_string())
				.is_none()
		);

		assert!(GraphQLErrorsOf("not json").is_none());
	}

	#[test]
	fn Request_Policy_Accepts_Only_The_Upstream_Values() {
		assert!(
			PolicyValidate(&json!({ "method": "GET", "path": "/" })).is_ok()
		);

		assert!(
			PolicyValidate(&json!({
				"options": { "priority": "interactive", "noCache": true },
				"policy": { "retry": false, "rateLimitResource": "agents:sandbox" },
			}))
			.is_ok()
		);

		assert!(
			PolicyValidate(&json!({ "options": { "priority": "later" } }))
				.expect_err("unknown priority")
				.Kind
				== "validation"
		);

		assert!(
			PolicyValidate(&json!({ "policy": { "retry": true } }))
				.expect_err("retry true")
				.Kind
				== "validation"
		);

		assert!(
			PolicyValidate(
				&json!({ "policy": { "rateLimitResource": "other" } })
			)
			.expect_err("unknown resource")
			.Kind
				== "validation"
		);
	}

	#[test]
	fn Manual_Redirect_Target_Is_Validated() {
		let Request = "https://api.github.com/repos/o/r/zipball";

		assert_eq!(
			ManualRedirectTarget(
				Some("https://codeload.github.com/o/r/zip/refs/heads/main"),
				Request
			),
			Ok(String::from(
				"https://codeload.github.com/o/r/zip/refs/heads/main"
			))
		);

		assert_eq!(
			ManualRedirectTarget(Some("/repositories/1/zipball"), Request),
			Ok(String::from("https://api.github.com/repositories/1/zipball"))
		);

		assert_eq!(
			ManualRedirectTarget(None, Request)
				.expect_err("missing location")
				.1,
			"malformedResponse"
		);

		assert_eq!(
			ManualRedirectTarget(Some("http://codeload.github.com/x"), Request)
				.expect_err("plain http")
				.1,
			"authorization"
		);

		assert_eq!(
			ManualRedirectTarget(
				Some("https://user:pass@codeload.github.com/x"),
				Request
			)
			.expect_err("credentials")
			.1,
			"authorization"
		);

		assert_eq!(
			ManualRedirectTarget(
				Some("https://codeload.github.com/x y"),
				Request
			)
			.expect_err("invalid target")
			.1,
			"malformedResponse"
		);
	}

	#[test]
	fn Rate_Limit_Cooldown_Reads_Retry_After_And_Reset() {
		assert_eq!(RateLimitCooldown(Some(30), None, None, 0.0), Some(30000.0));

		assert_eq!(
			RateLimitCooldown(None, Some("0"), Some("2000"), 1_000_000.0),
			Some(1_000_000.0)
		);

		assert_eq!(
			RateLimitCooldown(None, Some("5"), Some("2000"), 1_000_000.0),
			None
		);

		assert_eq!(RateLimitCooldown(None, Some("0"), None, 0.0), None);
	}
}

use std::sync::{
	Arc,
	Mutex,
	MutexGuard,
	OnceLock,
	atomic::{AtomicBool, Ordering},
};

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};
use url::Url;
use Common::Authentication::ContractAuthentication as _;

use crate::Environment::MountainEnvironment::MountainEnvironment;
