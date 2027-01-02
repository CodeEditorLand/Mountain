//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWriteNative: write a file and notify Cocoon
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire methods
//!   `file:write` / `file:writeFile`; accepts a string body or a `{buffer:
//!   number[] | base64}` VSBuffer, writes the file through the typed local
//!   file-operation port (which creates missing parents), spawns
//!   `$acceptModelSaved` to `cocoon-main`, and returns the encoded metadata
//!   (`mtime`/size) from the post-write stat.
//! - `MUST` return metadata for the written path so the provider cache updates
//!   instead of reporting a stale etag.
//! - Refuses a missing path or content, an unsupported buffer shape, a write
//!   failure and a post-write stat failure with error strings (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Parent-directory creation is part of the port's `Write` operation; a
//!   parent creation failure is reported as the write failure.
//! - The `$acceptModelSaved` notification is spawned; its failures are logged,
//!   not returned.
//! - The base64 branch falls back to raw UTF-8 bytes when decoding fails.
//! - The numeric first-argument `file:write` form is dispatched to
//!   `FileWriteFd` before this handler.

/// Writes the file described by `<Arguments>` and returns its encoded
/// metadata.
///
/// # Errors
///
/// Returns an error string when the path or content is missing, the buffer
/// format is unsupported, the write fails, or the post-write stat fails.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let ResourceArg = Arguments.get(0).ok_or("Missing file path")?;

	// Capture the `external` field (full file:// URI) from the URI object
	// for the $acceptModelSaved notification before we consume the path.
	let ExternalURI =
		M!(ResourceArg |> Key("external") |> Texted |> Map(str::to_string));

	let Path = extract_path_from_arg(ResourceArg)?;

	let Bytes = crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::BufferBytes::Fn(
		Arguments.get(1).ok_or("Missing file content")?,
	)?;

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Start = Clock.Uptime();

	Async::Adapter::New(Local::PortLocal::New())
		.Write(std::path::Path::new(&Path), &Bytes)
		.await
		.map_err(|E| format!("Failed to write file: {} (path: {})", E, Path))?;

	dev_log!(
		"vfs",
		"file:write ok path={} bytes={} ms={}",
		Path,
		Bytes.len(),
		Clock.Uptime().saturating_sub(Start).as_millis()
	);

	// Notify Cocoon that the model on disk now matches the editor buffer so
	// `onDidSaveTextDocument` fires for subscribed extensions. Build a file://
	// URI from `external` (preferred) or the path string. The path fallback
	// goes through `URL::from_file_path` so a Windows drive path becomes
	// `file:///C:/...`; a literal prefix yields `file://C:\...`, which has no
	// `/` after the authority and parses with an empty path.
	let FileURI = ExternalURI.unwrap_or_else(|| {
		crate::VSCode::base::common::uri::URI::file::URL::Fn(
			std::path::Path::new(&Path),
		)
	});

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$acceptModelSaved".to_string(),
				json!({ "uri": FileURI }),
			)
			.await
			{
				Err(Error) => {
					if format!("{:?}", Error).contains("ClientNotConnected") {
						dev_log!(
							"vfs-verbose",
							"[FileWriteNative] $acceptModelSaved skipped (Cocoon \
						 not yet connected)"
						);
					} else {
						dev_log!(
							"vfs",
							"warn: [FileWriteNative] $acceptModelSaved notify \
						 failed: {:?}",
							Error
						);
					}
				},

				Ok(_) => {},
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	// Return mtime/size so VS Code's DiskFileSystemProvider can update its
	// FileStatWithMetadata cache - prevents a spurious "file changed on disk"
	// conflict caused by the pre-write etag being stale after the write.
	match tokio::fs::metadata(&Path).await {
		Ok(Meta) => Ok(
			crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::MetadataEncoding::Fn(
				&Meta,
			),
		),

		// Write succeeded but post-write stat failed (e.g. NFS race, EPERM).
		// Returning null here causes DiskFileSystemProvider to receive
		// null.mtime → TypeError → document flips to conflict state even though
		// the write was fine. Propagate the error so the caller retries the
		// stat instead.
		Err(E) => {
			Err(format!("file:write post-stat failed for {}: {}", Path, E))
		},
	}
}

use serde_json::{Value, json};
use Hosted::File::Port::{Async, Async::PortAsync as _, Local};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	dev_log,
};
