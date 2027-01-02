//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Operations::ApplyEditsToDisk: splice a list of `TextEditDTO`-shaped edits into the file at `URIString`

/// Splice a list of `TextEditDTO`-shaped edits into the file at
/// `URIString`. Edits are applied in **descending** start offset so
/// each subsequent edit's offsets stay valid. Errors propagate as
/// `Error::Common::ErrorCommon::FromStandardIOError` for read/write failures
/// and `Error::Common::ErrorCommon::InvalidArgument` for an unsupported URI
/// scheme.
pub(crate) async fn Fn(
	URIString: &str,

	TextEdits: &[Value],
) -> Result<(), Error_Common::ErrorCommon> {
	// A `file://` URI must be decoded through `URL::to_file_path` so percent
	// escapes and the Windows `/C:/...` drive form become a native path; a
	// bare absolute path is accepted as-is.
	let RawPath: PathBuf = if URIString.starts_with("file://") {
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(URIString)
	} else if URIString.starts_with('/')
		|| (Hosted::Platform::Is_Windows::Const
			&& Path::new(URIString).is_absolute())
	{
		PathBuf::from(URIString)
	} else {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "uri".into(),
			Reason: format!(
				"ApplyWorkSpaceEdit: unsupported scheme in {}",
				URIString
			),
		});
	};

	let Path = RawPath.as_path();

	let Original = tokio::fs::read_to_string(Path).await.map_err(|Error| {
		Error_Common::ErrorCommon::FromStandardIOError(
			Error,
			Path.to_path_buf(),
			"ApplyWorkSpaceEdit.Read",
		)
	})?;

	// Convert (line, character) positions to absolute byte offsets via
	// a single line-prefix scan. Edits referencing positions past EOF
	// are clamped to EOF (matches VS Code's bulk-edit forgiving
	// semantics on truncated files).
	let LineOffsets = ComputeLineOffsets::Fn(&Original);

	let mut WithOffsets: Vec<(usize, usize, String)> =
		Vec::with_capacity(TextEdits.len());

	for Edit in TextEdits {
		let StartLine = Edit
			.pointer("/range/start/line")
			.and_then(Value::as_u64)
			.unwrap_or(0) as usize;

		let StartChar = Edit
			.pointer("/range/start/character")
			.and_then(Value::as_u64)
			.unwrap_or(0) as usize;

		let EndLine = Edit
			.pointer("/range/end/line")
			.and_then(Value::as_u64)
			.unwrap_or(StartLine as u64) as usize;

		let EndChar = Edit
			.pointer("/range/end/character")
			.and_then(Value::as_u64)
			.unwrap_or(StartChar as u64) as usize;

		let NewText = M!(Edit |> Key("newText") |> Texted |> Or("") |> Genic);

		WithOffsets.push((
			LinePosToOffset::Fn(&LineOffsets, &Original, StartLine, StartChar),
			LinePosToOffset::Fn(&LineOffsets, &Original, EndLine, EndChar),
			NewText,
		));
	}

	WithOffsets.sort_by(|A, B| B.0.cmp(&A.0));

	let mut Mutated = Original;

	for (Start, End, NewText) in WithOffsets {
		let SafeStart = Start.min(Mutated.len());

		let SafeEnd = End.max(SafeStart).min(Mutated.len());

		Mutated.replace_range(SafeStart..SafeEnd, &NewText);
	}

	// Write via tempfile + rename for atomicity. Avoids torn writes
	// if the process is killed mid-mutation.
	let TempPath = Path.with_extension(format!(
		"{}.land-tmp-{}",
		Path.extension().and_then(|E| E.to_str()).unwrap_or("tmp"),
		std::process::id()
	));

	tokio::fs::write(&TempPath, Mutated.as_bytes()).await.map_err(|Error| {
		Error_Common::ErrorCommon::FromStandardIOError(
			Error,
			TempPath.clone(),
			"ApplyWorkSpaceEdit.Write",
		)
	})?;

	tokio::fs::rename(&TempPath, Path).await.map_err(|Error| {
		Error_Common::ErrorCommon::FromStandardIOError(
			Error,
			Path.to_path_buf(),
			"ApplyWorkSpaceEdit.Rename",
		)
	})?;

	use std::path::Path;

	Ok(())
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

use crate::Environment::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
