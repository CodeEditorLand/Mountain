//! Wire method `file:write` / `file:writeFile`. Accepts either a plain
//! string body or a `{ buffer: number[] | base64 }` VSBuffer. Parent
//! directory is created best-effort. After a successful write, fires
//! `$acceptModelSaved` to Cocoon so `onDidSaveTextDocument` reaches
//! extensions (T1.4 save notification).

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let ResourceArg = Arguments.get(0).ok_or("Missing file path")?;

	// Capture the `external` field (full file:// URI) from the URI object
	// for the $acceptModelSaved notification before we consume the path.
	let ExternalURI = ResourceArg
		.as_object()
		.and_then(|O| O.get("external"))
		.and_then(|V| V.as_str())
		.map(|S| S.to_string());

	let Path = extract_path_from_arg(ResourceArg)?;

	let Content = Arguments.get(1).ok_or("Missing file content")?;

	let Bytes = match Content.as_str() {
		Some(S) => S.as_bytes().to_vec(),

		_ => {
			match Content.as_object() {
				Some(Obj) => {
					match Obj.get("buffer") {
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
							T!(serde_json::to_string(Content) |> Default)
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

	// T1.4 - notify Cocoon that the model on disk now matches the editor
	// buffer so `onDidSaveTextDocument` fires for subscribed extensions.
	// Build a file:// URI from `external` (preferred) or the path string.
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
