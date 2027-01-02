//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::HasLocalData: `userDataSync:hasLocalData`

/// `userDataSync:hasLocalData`.
pub fn Fn() -> bool { !super::super::LocalData::Load::Fn().is_empty() }
