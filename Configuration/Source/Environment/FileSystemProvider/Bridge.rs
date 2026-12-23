//! # LibraryMountain::Environment::FileSystemProvider::Bridge: forward to `ExtHostFileSystem`
//!
//! ## Contract
//!
//! - `Stat`, `ReadFile`, `ReadDirectory`, `WriteFile`, `CreateDirectory`,
//!   `Delete`, `Rename` and `Copy` forward one provider operation to the
//!   extension host through `Vine::Client::SendRequest::Fn` on the
//!   registration's sidecar, using the reverse route names `fs.stat`,
//!   `fs.readFile`, `fs.readdir`, `fs.writeFile`, `fs.mkdir`, `fs.delete`,
//!   `fs.rename` and `fs.copy`.
//! - `MUST` send object payloads with `handle` and `resource` (or `oldUri` /
//!   `newUri`), base64 `content` for `fs.writeFile`, and `options`
//!   (`{create, overwrite}` / `{recursive, useTrash}` / `{overwrite}`) where
//!   the ext-host proxy expects them (mechanism: `json!` payload builders).
//! - `Watch` and `Unwatch` forward one provider watch lifecycle to the
//!   extension host through `Vine::Client::SendRequest::Fn` using the reverse
//!   route names `fs.watch` (`{handle, session, resource, options}`) and
//!   `fs.unwatch` (`{handle, session}`), which the extension host maps to
//!   `ExtHostFileSystem.$watch` / `$unwatch`.
//! - `MUST` decode a `fs.readFile` reply from `{ "buffer": "<base64>" }`,
//!   `{ "data": "<base64>" }`, a bare base64 string, a byte array or a
//!   numeric-keyed object, and refuse any other shape (mechanism:
//!   `DecodeBytes` `match`).
//! - `MUST` refuse write-family calls against a provider registered with the
//!   `Readonly` capability, and `Copy` against a provider without the
//!   `FileFolderCopy` capability, before any reverse call (mechanism:
//!   `RequireWritable` / `HasCapability`).
//! - `Delete` clears `useTrash` when the provider lacks the `Trash`
//!   capability, matching `IFileService.del`'s fallback to a normal delete.
//! - `CreateDirectory` with `Recursive == true` creates missing ancestors by
//!   calling `fs.mkdir` from the root segment down, tolerating an "already
//!   exists" failure when a follow-up `fs.stat` reports a directory.
//! - `WriteFile` with `create == true`, `Rename` and `Copy` ensure the target's
//!   parent directory exists (recursive `fs.mkdir` walk) before the write or
//!   move, mirroring `IFileService`'s mkdirp behaviour.
//! - Refuses an unregistered scheme with `Registry::UnsupportedSchemeMessage`
//!   and a transport/remote failure with the Vine error text (mechanism:
//!   `Result<_, String>`).
//!
//! ## Limits
//!
//! - Every call uses a fixed timeout (15 s for reads/stat, 30 s for writes) and
//!   cannot be cancelled; a provider that hangs fails the request at the
//!   timeout.
//! - The reverse bridge currently addresses the sidecar recorded at
//!   registration; cross-sidecar forwarding and multi-host schemes are not
//!   modelled.
//! - `ReadFile` and `ReadDirectory` allocate the whole reply in memory; chunked
//!   streaming (`$open`/`$read`/`$close`) is not bridged.
//! - Provider watches are addressed by a caller-supplied numeric session; the
//!   bridge does not persist sessions or synthesize file events (the extension
//!   host owns the provider watch and pushes events through its own channel).
//! - Provider error codes are carried as message text: the reverse bridge does
//!   not preserve `FileSystemProviderErrorCode` separately from the message.
//! - `Rename`/`Copy` ensure the target parent before the provider validates the
//!   source, so a failed move can leave newly created empty target parents.
//!
//! Because: Mountain is the main-thread side of the extension-host bridge, so
//! `workspace.fs` and `FileSystem.*` operations on a non-`file` scheme must
//! call the ext-host provider proxy instead of touching local disk.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use Common::FileSystem::DTO::{Stat, Type};

use super::Registry::{self, Registration};

/// Timeout for read-only provider operations (stat, readdir, readFile).
const ReadTimeoutMilliseconds:u64 = 15_000;

/// Timeout for mutating provider operations (writeFile, mkdir, delete, rename,
/// copy).
const WriteTimeoutMilliseconds:u64 = 30_000;

/// Sends one reverse request to the sidecar that owns the provider.
async fn Send(
	Registration:&Registration,

	Method:&str,

	Payload:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, String> {
	crate::Vine::Client::SendRequest::Fn(
		&Registration.SideCarIdentifier,
		Method.to_string(),
		Payload,
		TimeoutMilliseconds,
	)
	.await
	.map_err(|Error| Error.to_string())
}

/// Returns the registration for `Scheme`, or the unsupported-scheme reason.
pub fn RegistrationFor(Scheme:&str) -> Result<Registration, String> {
	Registry::Lookup(Scheme)
		.ok_or_else(|| Registry::UnsupportedSchemeMessage(Scheme))
}

/// Refuses a mutating call against a read-only provider.
fn RequireWritable(Registration:&Registration) -> Result<(), String> {
	match Registration.ReadOnly {
		true => {
			let Base = format!(
				"File system provider for scheme '{}' is read-only",
				Registration.Scheme
			);

			let Reason = match Registration.ReadOnlyMessage.as_ref() {
				Some(Value::String(Text)) if !Text.is_empty() => {
					Some(Text.as_str())
				},

				Some(Message) => Message
					.get("value")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty()),

				None => None,
			};

			Err(match Reason {
				Some(Text) => format!("{}: {}", Base, Text),

				None => Base,
			})
		},

		false => Ok(()),
	}
}

/// Ensures the parent directory of `Resource` exists, creating missing
/// ancestors recursively.
pub async fn EnsureParentDirectory(
	Registration:&Registration,

	Resource:&Value,
) -> Result<(), String> {
	let Path = Resource.get("path").and_then(Value::as_str).unwrap_or("");

	let Trimmed = Path.trim_end_matches('/');

	let Some(Index) = Trimmed.rfind('/') else {
		return Ok(());
	};

	let RawParent = &Trimmed[..Index];

	if RawParent.is_empty() && !Trimmed.starts_with('/') {
		return Ok(());
	}

	let ParentPath = match RawParent.is_empty() {
		true => "/",

		false => RawParent,
	};

	if ParentPath == "/" {
		return Ok(());
	}

	let mut Parent = Resource.clone();

	if let Some(Object) = Parent.as_object_mut() {
		Object.insert("path".to_string(), Value::String(ParentPath.to_string()));

		Object.insert("query".to_string(), Value::String(String::new()));

		Object.insert("fragment".to_string(), Value::String(String::new()));
	}

	CreateDirectory(Registration, Parent, true).await
}

/// Returns metadata for `Resource`.
pub async fn Stat(
	Registration:&Registration,

	Resource:Value,
) -> Result<Value, String> {
	Send(
		Registration,
		"fs.stat",
		json!({
			"handle": Registration.Handle,
			"resource": Resource,
		}),
		ReadTimeoutMilliseconds,
	)
	.await
}

/// Reads the bytes of `Resource`.
pub async fn ReadFile(
	Registration:&Registration,

	Resource:Value,
) -> Result<Vec<u8>, String> {
	let Reply = Send(
		Registration,
		"fs.readFile",
		json!({
			"handle": Registration.Handle,
			"resource": Resource,
		}),
		ReadTimeoutMilliseconds,
	)
	.await?;

	DecodeBytes(&Reply)
}

/// Lists the directory `Resource` as `(Name, FileTypeBits)` pairs.
pub async fn ReadDirectory(
	Registration:&Registration,

	Resource:Value,
) -> Result<Vec<(String, u8)>, String> {
	let Reply = Send(
		Registration,
		"fs.readdir",
		json!({
			"handle": Registration.Handle,
			"resource": Resource,
		}),
		ReadTimeoutMilliseconds,
	)
	.await?;

	DirectoryEntries(&Reply)
}

/// Writes `Content` to `Resource` with `Options` (`{create, overwrite}`).
pub async fn WriteFile(
	Registration:&Registration,

	Resource:Value,

	Content:Vec<u8>,

	Options:Value,
) -> Result<(), String> {
	RequireWritable(Registration)?;

	let Create = Options
		.get("create")
		.and_then(Value::as_bool)
		.unwrap_or(true);

	if Create {
		EnsureParentDirectory(Registration, &Resource).await?;
	}

	let Encoded = STANDARD.encode(&Content);

	Send(
		Registration,
		"fs.writeFile",
		json!({
			"content": Encoded,
			"handle": Registration.Handle,
			"options": Options,
			"resource": Resource,
		}),
		WriteTimeoutMilliseconds,
	)
	.await
	.map(|_| ())
}

/// Creates `Resource`, creating missing ancestors when `Recursive`.
pub async fn CreateDirectory(
	Registration:&Registration,

	Resource:Value,

	Recursive:bool,
) -> Result<(), String> {
	RequireWritable(Registration)?;

	if !Recursive {
		return Send(
			Registration,
			"fs.mkdir",
			json!({
				"handle": Registration.Handle,
				"resource": Resource,
			}),
			WriteTimeoutMilliseconds,
		)
		.await
		.map(|_| ());
	}

	let Path = Resource
		.get("path")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Segments:Vec<&str> =
		Path.split('/').filter(|Segment| !Segment.is_empty()).collect();

	if Segments.is_empty() {
		return Send(
			Registration,
			"fs.mkdir",
			json!({
				"handle": Registration.Handle,
				"resource": Resource,
			}),
			WriteTimeoutMilliseconds,
		)
		.await
		.map(|_| ());
	}

	let LeadingSlash = Path.starts_with('/');

	let mut Prefix = String::new();

	for Segment in Segments {
		if LeadingSlash || !Prefix.is_empty() {
			Prefix.push('/');
		}

		Prefix.push_str(Segment);

		let mut Ancestor = Resource.clone();

		if let Some(Object) = Ancestor.as_object_mut() {
			Object.insert("path".to_string(), Value::String(Prefix.clone()));

			Object.insert("query".to_string(), Value::String(String::new()));

			Object.insert("fragment".to_string(), Value::String(String::new()));
		}

		if let Err(Error) = Send(
			Registration,
			"fs.mkdir",
			json!({
				"handle": Registration.Handle,
				"resource": Ancestor.clone(),
			}),
			WriteTimeoutMilliseconds,
		)
		.await
		{
			// A provider may refuse an existing directory; treat it as
			// success when stat confirms the entry is a directory.
			let AlreadyDirectory =
				match Stat(Registration, Ancestor).await {
					Ok(Reply) => match StatFromIStat(&Reply) {
						Ok(Info) => Type::Bits::Struct::New(
							Info.FileType,
						)
						.IsDirectory(),

						Err(_) => false,
					},

					Err(_) => false,
				};

			if !AlreadyDirectory {
				return Err(Error);
			}
		}
	}

	Ok(())
}

/// Deletes `Resource` with `Options` (`{recursive, useTrash}`).
pub async fn Delete(
	Registration:&Registration,

	Resource:Value,

	mut Options:Value,
) -> Result<(), String> {
	RequireWritable(Registration)?;

	// A provider without the Trash capability falls back to a normal delete,
	// matching `IFileService.del`'s capability check.
	if Options
		.get("useTrash")
		.and_then(Value::as_bool)
		.unwrap_or(false)
		&& !Registration.HasCapability(Registry::CapabilityTrash)
	{
		if let Some(Object) = Options.as_object_mut() {
			Object.insert("useTrash".to_string(), Value::Bool(false));
		}
	}

	Send(
		Registration,
		"fs.delete",
		json!({
			"handle": Registration.Handle,
			"options": Options,
			"resource": Resource,
		}),
		WriteTimeoutMilliseconds,
	)
	.await
	.map(|_| ())
}

/// Renames `OldUri` to `NewUri` with `Options` (`{overwrite}`).
pub async fn Rename(
	Registration:&Registration,

	OldUri:Value,

	NewUri:Value,

	Options:Value,
) -> Result<(), String> {
	RequireWritable(Registration)?;

	EnsureParentDirectory(Registration, &NewUri).await?;

	Send(
		Registration,
		"fs.rename",
		json!({
			"handle": Registration.Handle,
			"newUri": NewUri,
			"oldUri": OldUri,
			"options": Options,
		}),
		WriteTimeoutMilliseconds,
	)
	.await
	.map(|_| ())
}

/// Copies `OldUri` to `NewUri` with `Options` (`{overwrite}`).
pub async fn Copy(
	Registration:&Registration,

	OldUri:Value,

	NewUri:Value,

	Options:Value,
) -> Result<(), String> {
	RequireWritable(Registration)?;

	if !Registration.HasCapability(Registry::CapabilityFileFolderCopy) {
		return Err(format!(
			"File system provider for scheme '{}' does not support copy",
			Registration.Scheme
		));
	}

	EnsureParentDirectory(Registration, &NewUri).await?;

	Send(
		Registration,
		"fs.copy",
		json!({
			"handle": Registration.Handle,
			"newUri": NewUri,
			"oldUri": OldUri,
			"options": Options,
		}),
		WriteTimeoutMilliseconds,
	)
	.await
	.map(|_| ())
}

/// Asks the extension host to watch `Resource` under `Session` for the
/// provider handle.
pub async fn Watch(
	Registration:&Registration,

	Resource:Value,

	Session:u64,

	Options:Value,
) -> Result<(), String> {
	Send(
		Registration,
		"fs.watch",
		json!({
			"handle": Registration.Handle,
			"options": Options,
			"resource": Resource,
			"session": Session,
		}),
		ReadTimeoutMilliseconds,
	)
	.await
	.map(|_| ())
}

/// Asks the extension host to stop watching `Session` for the provider handle.
pub async fn Unwatch(
	Registration:&Registration,

	Session:u64,
) -> Result<(), String> {
	Send(
		Registration,
		"fs.unwatch",
		json!({
			"handle": Registration.Handle,
			"session": Session,
		}),
		ReadTimeoutMilliseconds,
	)
	.await
	.map(|_| ())
}

/// Decodes a `fs.readFile` reply into raw bytes.
///
/// # Errors
///
/// Returns `Err` when the reply is not a base64 string, a byte array, a
/// `{buffer}` / `{data}` wrapper, or a numeric-keyed byte object.
pub fn DecodeBytes(Reply:&Value) -> Result<Vec<u8>, String> {
	match Reply {
		Value::String(Text) => STANDARD.decode(Text).map_err(|Error| {
			format!("invalid base64 reply: {}", Error)
		}),

		Value::Array(Items) => {
			let mut Bytes = Vec::with_capacity(Items.len());

			for Item in Items {
				match Item.as_u64() {
					Some(Number) if Number <= 255 => {
						Bytes.push(Number as u8);
					},

					_ => {
						return Err(
							"reply array contains a non-byte value"
								.to_string(),
						);
					},
				}
			}

			Ok(Bytes)
		},

		Value::Object(Map) => {
			if let Some(Inner) = Map.get("buffer").or_else(|| Map.get("data")) {
				return DecodeBytes(Inner);
			}

			let mut Pairs:Vec<(usize, u8)> = Vec::new();

			for (Key, Each) in Map {
				let Ok(Index) = Key.parse::<usize>() else {
					continue;
				};

				match Each.as_u64() {
					Some(Number) if Number <= 255 => {
						Pairs.push((Index, Number as u8));
					},

					_ => {
						return Err(
							"numeric reply object contains a non-byte value"
								.to_string(),
						);
					},
				}
			}

			if Pairs.is_empty() {
				return Err(
					"reply object is not a buffer".to_string()
				);
			}

			Pairs.sort_by_key(|(Index, _)| *Index);

			Ok(Pairs.into_iter().map(|(_, Byte)| Byte).collect())
		},

		_ => Err("reply is not a buffer".to_string()),
	}
}

/// Converts an ext-host `IStat` reply into the Common `Stat::Struct` DTO.
///
/// # Errors
///
/// Returns `Err` when the reply is not an object.
pub fn StatFromIStat(Reply:&Value) -> Result<Stat::Struct, String> {
	let Object = Reply
		.as_object()
		.ok_or_else(|| "provider returned a non-object stat".to_string())?;

	let Number = |Key:&str| -> u64 {
		Object.get(Key).and_then(Value::as_u64).unwrap_or(0)
	};

	Ok(Stat::Struct {
		CreationTime:Number("ctime"),

		FileType:Number("type") as u8,

		ModificationTime:Number("mtime"),

		Permissions:Object
			.get("permissions")
			.and_then(Value::as_u64)
			.map(|Permission| Permission as u32),

		Size:Number("size"),
	})
}

/// Converts a `Stat::Struct` into the `{is_directory, is_file, mtime, size,
/// type}` JSON shape the generic `fs.stat` handlers return.
pub fn StatJson(Info:&Stat::Struct) -> Value {
	let Bits = Type::Bits::Struct::New(Info.FileType);

	json!({
		"is_directory": Bits.IsDirectory(),
		"is_file": Bits.IsFile(),
		"mtime": Info.ModificationTime,
		"size": Info.Size,
		"type": match Bits.IsDirectory() { true => 2, false => 1 },
	})
}

/// Maps VS Code `FileType` bits to the Common elementary `Type::Enum`.
pub fn TypeFromBits(Bits:u8) -> Type::Enum {
	if Bits & Type::Bits::SymbolicLink != 0 {
		Type::Enum::SymbolicLink
	} else if Bits & Type::Bits::Directory != 0 {
		Type::Enum::Directory
	} else if Bits & Type::Bits::File != 0 {
		Type::Enum::File
	} else {
		Type::Enum::Unknown
	}
}

/// Converts a `fs.readdir` reply into `(Name, FileTypeBits)` pairs.
///
/// # Errors
///
/// Returns `Err` when the reply is not an array of `[name, type]` pairs or
/// `{name, type}` objects.
pub fn DirectoryEntries(Reply:&Value) -> Result<Vec<(String, u8)>, String> {
	let Items = Reply
		.as_array()
		.ok_or_else(|| "provider returned a non-array listing".to_string())?;

	let mut Entries = Vec::with_capacity(Items.len());

	for Item in Items {
		match Item {
			Value::Array(Pair) if Pair.len() >= 2 => {
				let Name = Pair[0]
					.as_str()
					.ok_or_else(|| {
						"entry name is not a string".to_string()
					})?
					.to_string();

				let FileType =
					Pair[1].as_u64().unwrap_or(0) as u8;

				Entries.push((Name, FileType));
			},

			Value::Object(Object) => {
				let Name = Object
					.get("name")
					.and_then(Value::as_str)
					.ok_or_else(|| {
						"entry object has no name".to_string()
					})?
					.to_string();

				let FileType = Object
					.get("type")
					.and_then(Value::as_u64)
					.unwrap_or(0) as u8;

				Entries.push((Name, FileType));
			},

			_ => {
				return Err(
					"unrecognised entry shape".to_string()
				);
			},
		}
	}

	Ok(Entries)
}
