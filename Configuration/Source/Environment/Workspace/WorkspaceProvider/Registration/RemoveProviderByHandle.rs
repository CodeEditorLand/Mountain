//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::RemoveProviderByHandle: leaf

use std::{
	collections::{HashMap, HashSet},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	DTO::Struct,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::Trait as _},
	Storage::Provider::Trait as _,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use globset::GlobBuilder;
use ignore::WalkBuilder;
use serde_json::{Value, json};
use tokio::sync::Notify;
use url::Url;
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
/// Removes the provider registered under `ProviderHandle` from `Registry` and
/// returns its scheme.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn(
	Registry:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct,

	ProviderHandle:u32,
) -> Option<String> {
	for Scheme in Registry.Keys() {
		let Matches = Registry
			.Get(&Scheme)
			.and_then(|Entry| Entry.get("handle").and_then(Value::as_u64))
			== Some(u64::from(ProviderHandle));

		if Matches {
			Registry.Remove(&Scheme);

			return Some(Scheme);
		}
	}

	None
}
