//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service: GitHub channel lease, credential and request owner
//!
//! ## Contract
//!
//! - `AcquireAnonymousClient::Fn(Arguments)`: registers one anonymous client
//!   lease for the caller-generated `clientId` (default github.com endpoints,
//!   no token); a duplicate lease is refused as a channel error; answers
//!   `null`.
//! - `AcquireClient::Fn(Arguments, Environment)`: resolves the caller's
//!   authorization context through the existing authentication owner
//!   (`Common::Authentication::ContractAuthentication::GetSessions` with
//!   `silent: true`), stores the account lease (token plus normalized
//!   REST/GraphQL endpoints) and answers the upstream `ClientResponse` tuple
//!   `[{ type: 'success', value: <resolved authorization> }, null]`; a
//!   resolution failure answers the upstream error tuple.
//! - `ReleaseClient::Fn(Arguments)` / `CancelRequest::Fn(Arguments)`: drop one
//!   lease and flag one pending request as cancelled; both answer `null`.
//! - `GitHub::Request::Fn(Arguments)`: executes one `ApiRequestMessage` tuple
//!   `[envelope, bodyText]` for target `rest`, `graphql` or `rawContent` and
//!   answers the upstream `ApiResponseMessage` tuple `[success, bodyText]` or
//!   the serialized error tuple. Targets `missionControl` and `connectors` have
//!   no Land endpoint and answer a typed `validation` error instead of a fake
//!   success.
//! - `CredentialsResolveClient::Fn` / `CredentialsGetToken::Fn`: serve the
//!   `githubCredentials` channel methods from the same credential owner:
//!   `resolveClient` answers `{ authorization, apiBaseUri, graphQlUri }` and
//!   `getToken` answers the session access token (or `null` when no session
//!   exists).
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
//!   content type (mechanism: the target guard in `Request::Execute::Fn`).
//! - `MUST` answer a raw-content download with the upstream 1 MiB byte limit: a
//!   larger body is a `responseTooLarge` error instead of a truncated or
//!   complete body (mechanism: `Request::BoundedBody::Fn`).
//! - `MUST` decode a GraphQL response `errors` array: a non-empty array answers
//!   a `request` error carrying the `graphQLErrors`, the status code and the
//!   response metadata, with the kind chosen like the stock
//!   `getGraphQLErrorKind` (mechanism:
//!   `Response::GraphQLErrorsOf::Fn`/`Response::GraphQLErrorKind::Fn`).
//! - `MUST` answer the upstream `{ type: 'rateLimit', retryAfterMs }` tuple
//!   when the server-directed cooldown (`Retry-After` or an exhausted
//!   `x-ratelimit-remaining: 0` with `x-ratelimit-reset`) cannot fit the
//!   remaining caller deadline budget (mechanism:
//!   `Request::RateLimitCooldown::Fn`).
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
//!   cache, and it never retries a request (`Request::PolicyValidate::Fn`).
//! - `missionControl` and `connectors` endpoints are not configured; a request
//!   for them answers a typed `validation` error.
//! - Cancellation is checked before dispatch and after the response arrives,
//!   not mid-request.
//! - `CredentialsGetToken::Fn` answers `null` when the session is absent
//!   instead of prompting; the credential broker never opens an interactive
//!   flow, and a lease keeps the token resolved at acquisition time (no token
//!   refresh).
//! - Lease events (`onDidInvalidate`, `onDidChangeCredentials`) are not pushed:
//!   the Mountain channel dispatcher has no server-to-renderer event channel
//!   for these wires.
//! - A non-ok REST response answers the success tuple with its status and body;
//!   the stock renderer rejects an unexpected status itself instead of the host
//!   throwing a `request` error with status code and body.
//!
//! ## Hierarchy
//!
//! - `Table`: the process-wide `Lease`, `ServiceState`, `State` and `Locked`.
//! - `Credential`: `AuthorizationRequest`, `GatewayClient`, `GatewayError`,
//!   `AuthorizationOf`, `ScopesMatch`, `NormalizeReadApiBase`,
//!   `DeriveEndpoints`, `SessionOf` and `ResolveAuthorization`.
//! - `Response`: upstream wire error tuples and GraphQL error decoding.
//! - `Request`: `Priorities`, `PolicyValidate`, `Execute`, `RootSend`,
//!   `Settings`, `Ship`, `BoundedBody`, `RateLimitCooldown`, `NowMilliseconds`
//!   and `RawContentByteLimit`.
//! - `Path`: `PathUnsafe`, `ReadUrl`, `RawContentUrl`, `ManualRedirectTarget`,
//!   `ValidRequestID`, `NextLinkOf` and `NextPagePath`.
//! - `Argument`: `FieldText` and `ClientIDOf`.
//! - `Test`: one leaf per unit test.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Table;

pub mod Credential;

pub mod Response;

pub mod Request;

pub mod Path;

pub mod Argument;

#[cfg(test)]
mod Test;
