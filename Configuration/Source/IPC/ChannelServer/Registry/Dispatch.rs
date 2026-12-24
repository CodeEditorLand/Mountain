//! # LibraryMountain::IPC::ChannelServer::Registry::Dispatch: channel dispatch and reply shapes
//!
//! Router for the reply/event shapes and channel dispatch; each child owns one
//! leaf.

#[path = "Published.rs"]
pub mod Published;

#[path = "Reply.rs"]
pub mod Reply;

#[path = "ArgumentsOf.rs"]
pub mod ArgumentsOf;

#[path = "Call.rs"]
pub mod Call;
