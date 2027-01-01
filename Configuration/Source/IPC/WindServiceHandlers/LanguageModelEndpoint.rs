//! # LibraryMountain::IPC::WindServiceHandlers::LanguageModelEndpoint: the out-of-box model-endpoint host channels
//!
//! ## Contract
//!
//! - Declares the per-wire handlers for the Land out-of-box
//!   `languageModelEndpoint` channel: `describe` and `complete`.
//! - `Endpoint` owns the environment-named OpenAI-compatible endpoint
//!   resolution (`Hosted::Environment::Read` + the shared
//!   `Common::Contract::Chat::ModelEndpoint::Endpoint` contract); `Describe` and
//!   `Complete` are thin typed dispatch over that one owner, and `Complete`
//!   sends the completion over the shared outbound client
//!   (`ExtensionManagement::Gallery::Transport::Client`).
//! - The channel is the transport for the typed `Chat/ModelEndpoint` contract:
//!   a provider lists `Endpoint::Information` and sends `Request::Body` to
//!   `Endpoint::CompletionsURL`; an unconfigured endpoint reports the honest
//!   unavailable state and never fabricates a model, key or session.
//! - `MUST NOT` hold behaviour at this level: each child owns its wire
//!   contract.
//!
//! ## Limits
//!
//! - Not generated: the Wind channel mirror (`Channel.Constants.ts`,
//!   `ChannelRouteMap.ts`, `HandlerRegistry.rs`) and the capability rows follow
//!   `Maintain Codegen Sync`; this module is the hand-authored owner they read.

/// `languageModelEndpoint:describe` handler.
pub mod Describe;

/// `languageModelEndpoint:complete` handler.
pub mod Complete;

/// Shared endpoint resolution and describe payload owner.
pub mod Endpoint;
