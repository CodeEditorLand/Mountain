//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileWriteNative: write a file and notify Cocoon
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire methods
//!   `file:write` / `file:writeFile`; accepts a string body or a `{buffer:
//!   number[] | base64}` VSBuffer, creates the parent directory best-effort,
//!   writes the file, spawns `$acceptModelSaved` to `cocoon-main`, and returns
//!   the encoded metadata (`mtime`/size) from the post-write stat.
//! - `MUST` return metadata for the written path so the provider cache updates
//!   instead of reporting a stale etag.
//! - Refuses a missing path or content, an unsupported buffer shape, a write
//!   failure and a post-write stat failure with error strings (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Parent-directory creation is best-effort: `create_dir_all` errors are
//!   ignored and the subsequent write reports the failure.
//! - The `$acceptModelSaved` notification is spawned; its failures are logged,
//!   not returned.
//! - The base64 branch falls back to raw UTF-8 bytes when decoding fails.
//! - The numeric first-argument `file:write` form is dispatched to
//!   `FileWriteFd` before this handler.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

/// Writes the file described by `<Arguments>` and returns its encoded
/// metadata.
///
/// # Errors
///
/// Returns an error string when the path or content is missing, the buffer
/// format is unsupported, the write fails, or the post-write stat fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let ResourceArg = Arguments.get(0).ok_or("Missing file path")?;

	// Capture the `external` field (full file:// URI) from the URI object
	// for the $acceptModelSaved notification before we consume the path.
	let ExternalURI =
		M!(ResourceArg |> Key("external") |> Texted |> Map(str::to_string));

	let Path = extract_path_from_arg(ResourceArg)?;

	let Content = Arguments.get(1).ok_or("Missing file content")?;

	let Bytes = match M!(Content |> Str) {
		Some(S) => S.as_bytes().to_vec(),

		_ => {
			match Content.as_object() {
				Some(Obj) => {
					match M!(Obj |> Key("buffer")) {
						Some(Buffer) => {
							match Buffer.as_array() {
								Some(Arr) => {
									Arr.iter()
										.filter_map(|V| {
											V.as_u64().map(|N| N as u8)
										})
										.collect()
								},

								_ => {
									match Buffer.as_str() {
										Some(S) => {
											// base64-encoded buffer (sent by
											// some VS Code serialisation
											// paths). Decode it; fall back to
											// raw UTF-8 bytes if not valid
											// base64.
											use base64::Engine as _;

											base64::engine::general_purpose::STANDARD
								.decode(S)
								.unwrap_or_else(|_| S.as_bytes().to_vec())
										},

										_ => {
											return Err("Unsupported buffer \
											            format"
												.to_string());
										},
									}
								},
							}
						},

						None => {
							M!(serde_json::to_string(Content) |> Default)
								.into_bytes()
						},
					}
				},

				_ => {
					return Err(
						"File content must be a string or VSBuffer".to_string()
					);
				},
			}
		},
	};

	match std::path::Path::new(&Path).parent() {
		Some(Parent) => {
			tokio::fs::create_dir_all(Parent).await.ok();
		},

		None => {},
	}

	let Start = std::time::Instant::now();

	tokio::fs::write(&Path, &Bytes)
		.await
		.map_err(|E| format!("Failed to write file: {} (path: {})", E, Path))?;

	let ElapsedMs = Start.elapsed().as_millis();

	dev_log!(
		"vfs",
		"file:write ok path={} bytes={} ms={}",
		Path,
		Bytes.len(),
		ElapsedMs
	);

	// Notify Cocoon that the model on disk now matches the editor buffer so
	// `onDidSaveTextDocument` fires for subscribed extensions. Build a file://
	// URI from `external` (preferred) or the path string.
	let FileURI = ExternalURI.unwrap_or_else(|| format!("file://{}", Path));

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptModelSaved".to_string(),
			json!({ "uri": FileURI }),
		)
		.await
		{
			Err(Error) => {
				let ErrStr = format!("{:?}", Error);

				if ErrStr.contains("ClientNotConnected") {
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
	});

	// Return mtime/size so VS Code's DiskFileSystemProvider can update its
	// FileStatWithMetadata cache - prevents a spurious "file changed on disk"
	// conflict caused by the pre-write etag being stale after the write.
	match tokio::fs::metadata(&Path).await {
		Ok(Meta) => Ok(
			crate::IPC::WindServiceHandlers::Utilities::MetadataEncoding::Fn(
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
