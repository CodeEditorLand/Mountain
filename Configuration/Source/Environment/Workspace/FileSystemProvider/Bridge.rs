//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge: forward to `ExtHostFileSystem`
//!
//! ## Contract
//!
//! - `Stat`, `ReadFile`, `ReadDirectory`, `WriteFile`, `CreateDirectory`,
//!   `Delete`, `Rename` and `Copy` forward one provider operation to the
//!   extension host through `Vine::Client::Dispatch::SendRequest::Fn` on the
//!   registration's sidecar, using the reverse route names `fs.stat`,
//!   `fs.readFile`, `fs.readdir`, `fs.writeFile`, `fs.mkdir`, `fs.delete`,
//!   `fs.rename` and `fs.copy`.
//! - `MUST` send object payloads with `handle` and `resource` (or `oldUri` /
//!   `newUri`), base64 `content` for `fs.writeFile`, and `options` (`{create,
//!   overwrite}` / `{recursive, useTrash}` / `{overwrite}`) where the ext-host
//!   proxy expects them (mechanism: `json!` payload builders).
//! - `Watch` and `Unwatch` forward one provider watch lifecycle to the
//!   extension host through `Vine::Client::Dispatch::SendRequest::Fn` using the
//!   reverse route names `fs.watch` (`{handle, session, resource, options}`)
//!   and `fs.unwatch` (`{handle, session}`), which the extension host maps to
//!   `ExtHostFileSystem.$watch` / `$unwatch`.
//! - `MUST` decode a `fs.readFile` reply from `{ "buffer": "<base64>" }`, `{
//!   "data": "<base64>" }`, a bare base64 string, a byte array or a
//!   numeric-keyed object, and refuse any other shape (mechanism: `DecodeBytes`
//!   `match`).
//! - `MUST` refuse write-family calls against a provider registered with the
//!   `Readonly` capability, and `Copy` against a provider without the
//!   `FileFolderCopy` capability, before any reverse call (mechanism:
//!   `RequireWritable` / `HasCapability`).
//! - `Delete` clears `useTrash` when the provider lacks the `Trash` capability,
//!   matching `IFileService.del`'s fallback to a normal delete.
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

#[cfg(test)]
mod Test {
	/// `DecodeBytes` accepts base64 strings, byte arrays, `{buffer}`/`{data}`
	/// wrappers and numeric-keyed byte objects, and refuses other shapes.
	#[test]
	fn decode_bytes_accepts_known_shapes_and_refuses_others() {
		let Encoded = STANDARD.encode([1u8, 2, 3]);

		assert_eq!(DecodeBytes::Fn(&json!(Encoded)), Ok(vec![1, 2, 3]));

		assert_eq!(DecodeBytes::Fn(&json!([4, 5])), Ok(vec![4, 5]));

		assert_eq!(
			DecodeBytes::Fn(&json!({ "buffer": Encoded })),
			Ok(vec![1, 2, 3])
		);

		assert_eq!(DecodeBytes::Fn(&json!({ "data": [6, 7] })), Ok(vec![6, 7]));

		assert_eq!(DecodeBytes::Fn(&json!({ "1": 9, "0": 8 })), Ok(vec![8, 9]));

		assert!(DecodeBytes::Fn(&json!([256])).is_err());

		assert!(DecodeBytes::Fn(&json!([-1])).is_err());

		assert!(DecodeBytes::Fn(&json!({ "not": "a buffer" })).is_err());

		assert!(DecodeBytes::Fn(&json!(true)).is_err());

		assert!(DecodeBytes::Fn(&json!("!!!")).is_err());
	}

	/// `StatFromIStat` maps the ext-host `IStat` fields into the Common DTO
	/// and refuses a non-object reply.
	#[test]
	fn stat_from_istat_maps_fields_and_refuses_non_objects() {
		let Info = StatFromIStat::Fn(&json!({
			"ctime": 10,
			"mtime": 20,
			"permissions": 4,
			"size": 30,
			"type": 2
		}))
		.expect("object stat");

		assert_eq!(Info.CreationTime, 10);

		assert_eq!(Info.ModificationTime, 20);

		assert_eq!(Info.Size, 30);

		assert_eq!(Info.FileType, 2);

		assert_eq!(Info.Permissions, Some(4));

		assert!(StatFromIStat::Fn(&json!("not an object")).is_err());
	}

	/// `StatJSON` reports directory/file bits and the numeric `type`.
	#[test]
	fn stat_json_reports_directory_and_file_bits() {
		assert_eq!(
			StatJSON::Fn(&Stat::DTOStat {
				CreationTime: 0,
				FileType: Type::Bits::Directory,
				ModificationTime: 5,
				Permissions: None,
				Size: 0,
			}),
			json!({
				"is_directory": true,
				"is_file": false,
				"mtime": 5,
				"size": 0,
				"type": 2
			})
		);

		let File = StatJSON::Fn(&Stat::DTOStat {
			CreationTime: 0,
			FileType: Type::Bits::File,
			ModificationTime: 6,
			Permissions: None,
			Size: 12,
		});

		assert_eq!(File["is_directory"], json!(false));

		assert_eq!(File["is_file"], json!(true));

		assert_eq!(File["type"], json!(1));

		assert_eq!(File["size"], json!(12));
	}

	/// `TypeFromBits` checks the symbolic-link bit before directory and file.
	#[test]
	fn type_from_bits_prefers_symbolic_link() {
		assert_eq!(
			TypeFromBits::Fn(Type::Bits::SymbolicLink),
			Type::ContractDTOEnum::SymbolicLink
		);

		assert_eq!(
			TypeFromBits::Fn(Type::Bits::Directory),
			Type::ContractDTOEnum::Directory
		);

		assert_eq!(
			TypeFromBits::Fn(Type::Bits::File),
			Type::ContractDTOEnum::File
		);

		assert_eq!(TypeFromBits::Fn(0), Type::ContractDTOEnum::Unknown);

		assert_eq!(
			TypeFromBits::Fn(Type::Bits::File | Type::Bits::Directory),
			Type::ContractDTOEnum::Directory
		);
	}

	/// `DirectoryEntries` accepts `[name, type]` pairs and `{name, type}`
	/// objects and refuses malformed replies.
	#[test]
	fn directory_entries_accepts_pairs_and_objects() {
		assert_eq!(
			DirectoryEntries::Fn(&json!([["a", 1], ["b", 2]])),
			Ok(vec![("a".to_string(), 1), ("b".to_string(), 2)])
		);

		assert_eq!(
			DirectoryEntries::Fn(&json!([{ "name": "c", "type": 2 }])),
			Ok(vec![("c".to_string(), 2)])
		);

		assert!(DirectoryEntries::Fn(&json!("not an array")).is_err());

		assert!(DirectoryEntries::Fn(&json!([[1, 2]])).is_err());

		assert!(DirectoryEntries::Fn(&json!([{ "type": 1 }])).is_err());

		assert!(DirectoryEntries::Fn(&json!([true])).is_err());
	}

	/// `RegistrationFor` returns the registration for a scheme or the
	/// unsupported-scheme message.
	#[test]
	fn registration_for_returns_registration_or_message() {
		let Entry = Registry::Register(
			"landtest-bridge",
			501,
			Registry::CapabilityFileReadWrite,
			None,
			"cocoon-bridge",
		)
		.expect("register");

		assert_eq!(
			RegistrationFor::Fn("LANDTEST-BRIDGE").map(|Found| Found.Handle),
			Ok(501)
		);

		assert_eq!(
			RegistrationFor::Fn("landtest-missing").err(),
			Some(Registry::UnsupportedSchemeMessage("landtest-missing"))
		);

		let _ = Registry::UnregisterByHandle(Entry.Handle);
	}

	use Common::FileSystem::DTO::{Stat, Type};
	use serde_json::json;

	use super::*;
}

pub mod Request;

pub mod Read;

pub mod Write;

pub mod Watch;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
pub use Request::*;
pub use Read::*;
pub use Write::*;
pub use Watch::*;

use super::Registry::{self, Registration};
