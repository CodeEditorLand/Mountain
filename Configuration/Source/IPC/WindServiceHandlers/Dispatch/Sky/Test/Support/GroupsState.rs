//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Test::Support::GroupsState: the SCM groups state map alias

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use Common::SourceControlManagement::DTO::Group;

/// The SCM groups state map shared by the replay test.
pub(in super::super) type Type =
	Arc<BBTreeMap<u64, HashMap<String, Group::Struct>>>;
