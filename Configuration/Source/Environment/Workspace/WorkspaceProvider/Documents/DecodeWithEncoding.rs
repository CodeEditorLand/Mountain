//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Documents::DecodeWithEncoding: decodes `Bytes` according to the `encoding` option (utf8 default, utf16le/utf-16le, latin1/iso8859-1)

/// Decodes `Bytes` according to the `encoding` option (utf8 default,
/// utf16le/utf-16le, latin1/iso8859-1).
pub(crate) fn Fn(Bytes: &[u8], Encoding: Option<&str>) -> String {
	match Encoding.map(str::to_ascii_lowercase).as_deref() {
		Some("utf16le") | Some("utf-16le") => {
			let Units: Vec<u16> = Bytes
				.chunks_exact(2)
				.map(|Chunk| u16::from_le_bytes([Chunk[0], Chunk[1]]))
				.collect();

			String::from_utf16_lossy(&Units)
		},

		Some("latin1") | Some("iso8859-1") | Some("iso-8859-1") => {
			Bytes.iter().map(|Byte| *Byte as char).collect()
		},

		_ => String::from_utf8_lossy(Bytes).to_string(),
	}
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
