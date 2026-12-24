//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Registration::URIComponentsOf: leaf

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
/// Builds the vanilla `UriComponents` record for `URI` (no leading `?`/`#` on
/// query/fragment), which `URI.revive` accepts on the ext-host side.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn(URI:&Url) -> Value {
	let RawAuthority = URI.authority();

	let Authority = match RawAuthority.rsplit_once('@') {
		Some((_, Host)) => Host,

		None => RawAuthority,
	};

	json!({
		"$mid": 1,
		"authority": Authority,
		"fragment": URI.fragment().unwrap_or(""),
		"path": URI.path(),
		"query": URI.query().unwrap_or(""),
		"scheme": URI.scheme(),
	})
}
