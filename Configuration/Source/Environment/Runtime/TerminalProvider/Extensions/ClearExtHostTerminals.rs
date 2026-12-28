//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals: drops the ext-host terminal ownership map

/// Drops every ext-host-id -> host-id ownership mapping recorded for the
/// previous extension-host session and advances the session generation.
/// Called when an extension host exits, is killed or a fresh one is launched,
/// so a new host reusing an old ext-host terminal id can never resolve to a
/// dead host terminal id.
pub(crate) fn Fn() { let _ = ExtHostTerminalOwnerMap().Clear(); }

use super::ExtHostTerminalOwnerMap::Fn as ExtHostTerminalOwnerMap;
