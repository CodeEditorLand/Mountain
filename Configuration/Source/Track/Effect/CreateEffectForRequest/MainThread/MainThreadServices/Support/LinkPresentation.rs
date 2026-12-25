//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::LinkPresentation: link-presentation provider and watcher helpers
//!
//! ## Contract
//!
//! - `LinkPresentationProviderHandleOf::Fn(&State, &str) -> Option<u32>`: finds
//!   the registered provider handle whose provider id (or registry key) matches
//!   `ProviderId`.
//! - `SendLinkPresentationCreateWatcher::Fn(&Environment, u32, u32, Value) ->
//!   Result<Value, String>`: sends
//!   `ExtHostDataChannels$createLinkPresentationWatcher` and returns the
//!   provider's initial presentation.
//! - `SendLinkPresentationAccept::Fn(&Environment, u32, Value) -> Result<(),
//!   String>`: sends `ExtHostDataChannels$acceptLinkPresentation`.
//! - `SendLinkPresentationDispose::Fn(&Environment, u32) -> Result<(),
//!   String>`: sends `ExtHostDataChannels$disposeLinkPresentationWatcher`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Provider handle lookup.
#[path = "LinkPresentation/LinkPresentationProviderHandleOf.rs"]
pub mod LinkPresentationProviderHandleOf;

/// Create-watcher request.
#[path = "LinkPresentation/SendLinkPresentationCreateWatcher.rs"]
pub mod SendLinkPresentationCreateWatcher;

/// Accept-presentation notification.
#[path = "LinkPresentation/SendLinkPresentationAccept.rs"]
pub mod SendLinkPresentationAccept;

/// Dispose-watcher notification.
#[path = "LinkPresentation/SendLinkPresentationDispose.rs"]
pub mod SendLinkPresentationDispose;
