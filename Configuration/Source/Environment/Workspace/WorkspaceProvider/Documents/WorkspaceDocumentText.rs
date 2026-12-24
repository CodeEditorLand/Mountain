//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Documents::WorkspaceDocumentText: leaf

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
/// Reads the text of `URI` from the open-document mirror, falling back to
/// reading a `file:` URI from disk.
pub(in crate::Environment::Workspace::WorkspaceProvider) async fn Fn(
	Environment:&MountainEnvironment,

	URI:&Url,
) -> Result<String, Error_Common::Enum> {
	let Key = URI.to_string();

	if let Some(Document) =
		Environment.ApplicationState.Feature.Documents.Get(&Key)
	{
		return Ok(Document.GetText());
	}

	let Path = URI.to_file_path().map_err(|_| {
		Error_Common::Enum::FileSystemIO {
			Description:format!("Cannot resolve document text for '{}'", Key),
			Path:PathBuf::from(URI.path()),
		}
	})?;

	std::fs::read_to_string(&Path).map_err(|Error| {
		Error_Common::Enum::FileSystemIO { Description:Error.to_string(), Path }
	})
}
