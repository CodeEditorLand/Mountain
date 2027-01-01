//! # LibraryMountain::Vine::Server::MountainVinegRPCService: incoming Cocoon calls
//!
//! ## Contract
//!
//! - `MountainVinegRPCService::MountainVinegRPCServiceMountainVinegRPCService`
//!   implements the `MountainService` gRPC trait: `process_cocoon_request`
//!   (request-response, JSON parameters dispatched through
//!   `Track::SideCarRequest::Fn`), `send_cocoon_notification` (fire-and-forget,
//!   dispatches by method name) and `cancel_operation`;
//!   `open_channel_from_cocoon` carries bidirectional `Envelope` frames over
//!   the same paths.
//! - `send_cocoon_notification` dispatches the explicit notification atoms
//!   first; an unhandled method claimed by a Track domain
//!   (`EffectClaims::Domain`, exact spelling first, then the `$`-stripped Relay
//!   spelling) is routed through `Track::SideCarRequest::Fn` so
//!   MainContext-style `$onDid*` / `$accept*` / `$update*` / `$set*` / `$show*`
//!   / `$hide*` / `$dispose*` / `$register*` / `$unregister*` / `$provide*`
//!   notifications reach the same providers and Sky channels as their request
//!   counterparts. Only methods no domain claims are logged as `notif-drop` and
//!   emitted as `cocoon:<method>`.
//! - `MountainVinegRPCService::MountainVinegRPCServiceMountainVinegRPCService::Create(<ApplicationHandle>, <RunTime>)
//!   -> Self` builds the service and installs its request handler on
//!   `Vine::Multiplexer::Multiplexer::MultiplexerMultiplexer::InstallRequestHandler`.
//! - `RegisterLanguageProvider(Handle, TypeName, Payload) -> bool` maps every
//!   `register_*` provider type to its `Common::LanguageFeature::DTO::
//!   ProviderType` variant and records it in
//!   `ApplicationState.Extension.ProviderRegistration`. Authentication
//!   selectors encode `[{"provider": id}]`, task selectors are wildcard and
//!   file-system selectors use the `scheme` field when present; every other
//!   type uses the caller's `languageSelector`/`language_selector` (default
//!   `[{"language":"*"}]`) and persists the payload's `options` object (or the
//!   whole payload when no `options` object is present) as `Options`, so
//!   semantic-token legends, trigger characters and edit kinds survive the gRPC
//!   registration path.
//! - `MUST` validate each request before dispatch: non-empty method name of at
//!   most 128 bytes and parameter payload of at most 4 MB (`ValidateRequest`).
//! - `MUST` register every validated request in `ActiveOperations` and
//!   unregister it on cancellation, completion and error paths so the map stays
//!   bounded by in-flight requests.
//! - `MUST` map failures to JSON-RPC error responses: `-32700` parse, `-32602`
//!   invalid params, `-32000` server failure, `-32004` not-found-like
//!   filesystem failure, `-32800` cancelled and `-32603` result serialization
//!   failure (mechanism: `match` on validation, parse and dispatch results).
//! - Under `ReactorSessions` `open_channel_from_cocoon` uses the bounded
//!   concurrent `CocoonSession::Run`: request and notification tasks run
//!   independently under a per-stream semaphore and `Cancel` still calls
//!   `cancel_operation` inline. Without the feature the pump stays sequential.
//!
//! ## Limits
//!
//! - Does not authenticate or authorize callers; transport limits are set by
//!   the tonic server in `Initialize`.
//! - `send_cocoon_notification` returns `Ok(Empty)` for unhandled methods after
//!   logging and emitting `cocoon:<method>`; the caller gets no rejection for
//!   an unknown method name.
//! - Does not guarantee every notification method has a dedicated Mountain
//!   atom: only the Mountain-specific ones do; others are relayed, handled in
//!   the dispatcher, or routed through the Track fallback when a domain claims
//!   the method. Methods no domain claims are still dropped after logging.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod MountainVinegRPCService;

pub mod ServiceConfig;

/// Bounded concurrent Cocoon stream session (`ReactorSessions`).
#[cfg(feature = "ReactorSessions")]
pub mod CocoonSession;

pub mod SpawnCocoonChannelReadPump;

pub mod VineIPCProvider;
