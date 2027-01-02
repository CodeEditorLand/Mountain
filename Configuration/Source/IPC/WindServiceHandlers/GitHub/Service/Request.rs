//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request: GitHub request policy, execution and HTTP send
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one policy check,
//!   request execution step, HTTP send configuration or limit constant.
//! - `Execute::Fn` dispatches `rest`, `graphql` and `rawContent` targets over
//!   the shared outbound client
//!   (`ExtensionManagement::Gallery::Transport::Client`), serializes failures
//!   in the upstream GitHub wire error shape and answers a typed `validation`
//!   error for `missionControl` and `connectors`.
//! - `MUST` answer a `redirect: 'manual'` request without following the
//!   redirect (`Settings::Struct.FollowRedirects`), enforce the raw-content
//!   1 MiB limit (`RawContentByteLimit::Const`) and answer the rate-limit tuple
//!   when the server cooldown cannot fit the remaining caller deadline budget
//!   (`RateLimitCooldown::Fn`).
//!
//! ## Limits
//!
//! - Request `options.priority`/`options.noCache` and the `policy` fields
//!   (`retry`, `credential`, `sensitive`, `rateLimitResource`) are validated
//!   against the upstream closed values and otherwise ignored: the host has no
//!   request scheduler, no in-flight coalescing queue and no ETag response
//!   cache, and it never retries a request (`PolicyValidate::Fn`).
//! - Cancellation is checked before dispatch and after the response arrives,
//!   not mid-request.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Priorities;

pub mod PolicyValidate;

pub mod Execute;

pub mod RootSend;

pub mod Settings;

pub mod Ship;

pub mod BoundedBody;

pub mod RateLimitCooldown;

pub mod NowMilliseconds;

pub mod RawContentByteLimit;
