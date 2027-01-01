//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication: the authentication methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `Authentication.GetSession`,
//!   `Authentication.GetAccounts`, `Authentication.OnSessionsChange` and the
//!   MainThread authentication methods `getSession`, `getAccounts`,
//!   `registerAuthenticationProvider`, `unregisterAuthenticationProvider`,
//!   `ensureProvider`, `removeSession`,
//!   `registerDynamicAuthenticationProvider`,
//!   `getSessionsForDynamicAuthProvider`, `promptForClientRegistration`,
//!   `promptForResourceClientSecret`, `sendDidChangeDynamicProviderInfo`,
//!   `sendDidChangeSessions`, `setSessionsForDynamicAuthProvider`,
//!   `showContinueNotification`, `showDeviceCodeModal` and `waitForUriHandler`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods and for the
//!   MainThread dynamic-provider methods.
//! - The `Matches` and `CreateEffect` leaves live at
//!   `Authentication/Matches.rs` and `Authentication/CreateEffect.rs`; the
//!   helpers live under the `Parameters` and `Secrets` child routers and the
//!   `IsSessionDTO` leaf.
//! - The MainThread authentication arms are backed by the live
//!   `Authentication::ContractAuthentication` implementation on
//!   `MountainEnvironment` (`Environment::AuthenticationProvider`):
//!   `getSession` and `getAccounts` read stored sessions/accounts (and
//!   reverse-call the registered provider when none is stored),
//!   `registerAuthenticationProvider` / `unregisterAuthenticationProvider` /
//!   `registerDynamicAuthenticationProvider` update the provider registry, and
//!   `removeSession` removes a stored session. `sendDidChangeSessions` merges
//!   `added`/`changed` sessions into `AuthenticationSessions`, drops `removed`
//!   sessions and mirrors the event to Cocoon; a provider failure is returned
//!   as `Err(String)`.
//! - Dynamic-provider state is persisted through `Secret::Provider::Trait` (the
//!   OS keyring, app-level namespace): client registration (`{
//!   authorizationServer, clientId, clientSecret, label }`) under
//!   `dynamicAuthProvider:clientRegistration:<providerId>` and the token array
//!   under `dynamicAuthProvider:sessions:<providerId>:<clientId>`.
//!   `registerDynamicAuthenticationProvider` and
//!   `sendDidChangeDynamicProviderInfo` write the registration,
//!   `getSessionsForDynamicAuthProvider` reads the token array (`null` when
//!   absent or malformed), and `setSessionsForDynamicAuthProvider` writes it
//!   and notifies Cocoon `$onDidChangeDynamicAuthProviderTokens`.
//! - Interactive prompts use the shared pending-UI request bridge
//!   (`Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn`):
//!   `showContinueNotification` asks a Yes/No `sky://ui/show-message-request`
//!   and returns whether Yes was clicked; `showDeviceCodeModal` asks a "Copy &
//!   Continue" prompt, copies the code with `arboard` and opens the
//!   verification URI through `sky://native/openExternal`;
//!   `promptForClientRegistration` asks consent plus client-id/secret input
//!   boxes and returns `{ clientId, clientSecret? }` or `null`;
//!   `promptForResourceClientSecret` asks one password input box and stores the
//!   answer under `mcp.oauth.clientSecret:<resource>:<clientId>` (`""` for a
//!   blank answer, `null` when cancelled).
//! - `ensureProvider` answers from the provider registry (Mountain has no
//!   provider-activation callback); `waitForUriHandler` is explicitly
//!   unsupported and returns `null`.
//! - `GetSession` and `GetAccounts` MUST proxy to Cocoon's
//!   `ExtHostAuthentication` target with a 5000 ms timeout; a failed proxy logs
//!   and returns `null` or `[]`.
//! - `OnSessionsChange` merges `added` sessions into `AuthenticationSessions`,
//!   removes `removed` sessions and MUST send
//!   `$onDidChangeAuthenticationSessions` to `cocoon-main`; a failed
//!   notification is non-fatal and returns `null`. Both session-change arms
//!   notify
//!   `MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn`.
//! - Session registry keys are built with
//!   `Environment::AuthenticationProvider::SessionKey::Fn`; this domain keeps
//!   no local `SessionKey` helper.
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `Authentication.GetSession`/`Authentication.GetAccounts` still surface
//!   Cocoon proxy failures as `null`/`[]` and `OnSessionsChange` returns `null`
//!   (the legacy proxy arms are non-fatal); the MainThread `getSession` /
//!   `getAccounts` arms propagate a provider failure as `Err(String)`.
//! - `waitForUriHandler` is not modelled: Mountain has no URI-callback dispatch
//!   channel (the deep-link route opens URLs through the workbench instead of
//!   resolving a pending handler), so it answers `null` rather than waiting.
//! - Workbench-internal providers (`__<extension>`, e.g. the language-model
//!   access provider) are not registered through
//!   `registerAuthenticationProvider`; `getSession`/`getAccounts` pass them to
//!   `AuthenticationProvider`, which returns or synthesizes the workbench's
//!   fake session instead of reverse-calling the extension host.
//! - The prompt bridge depends on a live Sky frontend and its 300 s
//!   `SendUserInterfaceRequest` timeout; a missing frontend or timeout surfaces
//!   as `Err(String)` (the ext host treats that as a failed prompt).
//! - `promptForResourceClientSecret` stores the secret in Mountain's keyring
//!   under the workbench's `mcp.oauth.clientSecret:` key; it does not populate
//!   the workbench's own `ISecretStorageService` cache.
//! - `Common::Authentication::ContractAuthentication::ValidateToken` is a
//!   host-side trait method only: the compiled
//!   `extHostAuthentication`/`mainThreadAuthentication` expose no
//!   `$validateToken` MainThread method, so there is no ext-host wire, reverse
//!   route or `EffectClaims` row for it and it is not reachable from this
//!   effect table.
//!
//! ## Modules
//!
//! - `Matches`: authentication method predicate.
//! - `CreateEffect`: authentication effect constructor.
//! - `IsSessionDTO`: session DTO validator.
//! - `Parameters`: provider id, scopes, session options and dynamic-provider
//!   argument readers.
//! - `Secrets`: keyring namespace, secret keys and secret read/write helpers.
//! - `Wire`: the native `auth:*` IPC wire contract over
//!   `Common::Authentication::ContractAuthentication` (array and object
//!   arguments), ready to fold into the Surface framework descriptor rows
//!   (task-52).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Authentication method predicate.
#[path = "Authentication/Matches.rs"]
pub mod Matches;

/// Authentication effect constructor.
#[path = "Authentication/CreateEffect.rs"]
pub mod CreateEffect;

/// Session DTO validator.
#[path = "Authentication/IsSessionDTO.rs"]
pub mod IsSessionDTO;

/// Authentication parameter readers.
#[path = "Authentication/Parameters.rs"]
pub mod Parameters;

/// Authentication secret helpers.
#[path = "Authentication/Secrets.rs"]
pub mod Secrets;

/// Native `auth:*` IPC wire contract.
#[path = "Authentication/Wire.rs"]
pub mod Wire;
