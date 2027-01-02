//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Documents::WorkspaceDocumentText: reads the text of `URI` from the open-document mirror, falling back to reading a `file:` URI from disk

/// Reads the text of `URI` from the open-document mirror, falling back to
/// reading a `file:` URI from disk.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	URI: &Url,
) -> Result<String, Error_Common::ErrorCommon> {
	let Key = URI.to_string();

	if let Some(Document) =
		Environment.ApplicationState.Feature.Documents.Get(&Key)
	{
		return Ok(Document.GetText());
	}

	let Path = URI.to_file_path().map_err(|_| {
		Error_Common::ErrorCommon::FileSystemIO {
			Description: format!("Cannot resolve document text for '{}'", Key),
			Path: PathBuf::from(URI.path()),
		}
	})?;

	std::fs::read_to_string(&Path).map_err(|Error| {
		Error_Common::ErrorCommon::FileSystemIO {
			Description: Error.to_string(),
			Path,
		}
	})
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	DTO::RuntimeDTO,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
	Workspace,
	Workspace::{EditApplier::WorkspaceEditApplier as _, Provider::WorkspaceProviderTrait as _},
};

use async_trait::async_trait;

use globset::GlobBuilder;

use ignore::WalkBuilder;

use serde_json::{Value, json};

use tokio::sync::Notify;

use url::Url;

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
