//! # LibraryMountain::IPC::ChannelServer::Registry::HasChannel: whether a vanilla channel is registered

/// Whether a vanilla channel is registered.
pub fn Fn(Channel: &str) -> bool { Prefix(Channel).is_some() }

use crate::IPC::ChannelServer::Registry::Prefix::Fn as Prefix;
