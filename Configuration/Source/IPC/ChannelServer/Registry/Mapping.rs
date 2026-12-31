//! # LibraryMountain::IPC::ChannelServer::Registry::Mapping: channel table and lookup
//!
//! Router for the vanilla channel table and mapping helpers; each child owns
//! one leaf.

#[path = "Channels.rs"]
pub mod Channels;

#[path = "KnownUnserved.rs"]
pub mod KnownUnserved;

#[path = "RendererChannels.rs"]
pub mod RendererChannels;

#[path = "Prefix.rs"]
pub mod Prefix;

#[path = "HasChannel.rs"]
pub mod HasChannel;

#[path = "Method.rs"]
pub mod Method;

#[path = "Requested.rs"]
pub mod Requested;
