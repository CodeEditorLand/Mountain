//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::SettleSearchInvocation: leaf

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
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::SearchInvocations::Fn as SearchInvocations;
use super::CloseSearchInvocation::Fn as CloseSearchInvocation;
/// Waits for the relayed `$handleFileMatch`/`$handleTextMatch` batches that
/// were issued before the `$provide*` reply to reach Mountain, then closes the
/// session and returns everything it collected.
///
/// The extension host fires each batch callback without awaiting it, so a
/// batch can arrive after the `$provide*` reverse request resolves; this
/// settles once no batch has arrived for a short quiet period (bounded by a
/// hard maximum wait).
pub(in crate::Environment::Workspace::WorkspaceProvider) async fn Fn(Session:u64) -> Vec<Value> {
	const QuietPeriod:Duration = Duration::from_millis(25);

	const MaximumWait:Duration = Duration::from_millis(500);

	let Started = Instant::now();

	loop {
		let Idle = {
			let Ok(Invocations) = SearchInvocations().lock() else {
				break;
			};

			match Invocations.get(&Session.to_string()) {
				Some(Invocation) => Invocation.LastBatchAt.elapsed(),

				None => QuietPeriod,
			}
		};

		if Idle >= QuietPeriod || Started.elapsed() >= MaximumWait {
			break;
		}

		tokio::time::sleep(Duration::from_millis(5)).await;
	}

	CloseSearchInvocation(Session)
}
