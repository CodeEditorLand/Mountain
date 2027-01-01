//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry: extension file-system provider registry
//!
//! ## Contract
//!
//! - `Register(<Scheme>, <Handle>, <Capabilities>, <ReadOnlyMessage>,
//!   <SideCarIdentifier>) -> Result<Registration, String>`: records the scheme
//!   → provider handle/capabilities entry in a process-global map, replacing
//!   any previous entry for the same scheme or handle.
//! - `RegisterWithExtension(<Scheme>, <Handle>, <Capabilities>,
//!   <ReadOnlyMessage>, <SideCarIdentifier>, <ExtensionIdentifier>)`: same as
//!   `Register` while also recording the contributing extension id when the
//!   caller has one (the ext host's positional registration has none).
//! - `UnregisterByHandle(<Handle>) -> Option<Registration>` and
//!   `UnregisterByScheme(<Scheme>) -> Option<Registration>`: remove the entry
//!   and its reverse handle mapping.
//! - `Lookup(<Scheme>) -> Option<Registration>`: returns the registration for a
//!   URI scheme.
//! - `Clear()`: removes every registration; called by the Cocoon lifecycle
//!   (`LaunchAndManageCocoonSideCar` before spawning a fresh host and
//!   `HardKillCocoon` when the host is killed) and by tests.
//! - `SchemeOf(<Text>) -> Option<String>`: extracts a non-`file` URI scheme
//!   from a path or URI string; returns `None` for bare paths, Windows drive
//!   paths (`C:\...`), and `file:` URIs.
//! - `Components(<Text>) -> Value` and `ResourceFrom(<Raw>, <FallbackText>) ->
//!   Value`: build the `{scheme, authority, path, query, fragment}` URI
//!   component object sent to `ExtHostFileSystem`; a raw URI object in the
//!   request parameters wins over parsing the text.
//! - `NumberAt(<Params>, <Key>, <Index>) -> Option<u64>`: reads a handle or
//!   capability count from an object field or positional argument, accepting a
//!   number, a numeric string, or a `{ "value": ... }` wrapper.
//! - `RegisterFromParams(<Params>) -> Result<Registration, String>` and
//!   `UnregisterFromParams(<Params>) -> Option<Registration>`: convenience
//!   adapters for the legacy `register_file_system_provider` /
//!   `unregister_file_system_provider` notification payloads (`{scheme, handle,
//!   capabilities, readOnlyMessage, sidecar}`).
//! - `MUST` normalize schemes to lowercase so URI scheme comparisons are stable
//!   (mechanism: `to_ascii_lowercase`).
//! - Refuses an empty or invalid scheme, the reserved `file` scheme, and a
//!   missing handle with `Err(String)`.
//!
//! ## Limits
//!
//! - The registry is in-memory and process-global: it is not persisted to
//!   `ApplicationState` or disk. It is cleared on every Cocoon launch (restart
//!   or reload) and on hard kill, so a new extension host starts empty until
//!   the next `registerFileSystemProvider` arrives.
//! - Capability bits are stored but only `Readonly`, `FileFolderCopy` and
//!   `PathCaseSensitive` are consulted by the bridge; the remaining VS Code
//!   flags (`Trash`, `FileOpenReadWriteClose`, atomic flags) are passed through
//!   as recorded but not enforced.
//! - A registration is keyed by scheme, not by authority: two providers for the
//!   same scheme (one per remote authority) cannot coexist.
//! - A raw URI object's `path`/`query`/`fragment` are forwarded verbatim (VS
//!   Code URI payloads are already decoded); only string URIs are parsed and
//!   percent-decoded.
//! - A relative local path containing a colon (`foo:bar`) is treated as a URI
//!   with scheme `foo`; absolute paths and Windows drive paths are not.
//!
//! Because: the generic-request handlers that forward `workspace.fs` calls do
//! not receive a `MountainEnvironment`, so the scheme table is shared process
//! state rather than a field of the environment.

pub mod Components;

pub mod Constants;

pub mod Lookup;

pub mod Parameters;

pub mod State;

pub mod Types;

#[cfg(test)]
mod Test;

pub use Types::Registration::TypesRegistration as Registration;

pub use Lookup::{

	Queries::{
		Clear::Fn as Clear,

		Lookup::Fn as Lookup,

		SchemeOf::Fn as SchemeOf,

		Snapshot::Fn as Snapshot,

		UnsupportedSchemeMessage::Fn as UnsupportedSchemeMessage,
	},

	Registration::{
		Register::Fn as Register,

		RegisterWithExtension::Fn as RegisterWithExtension,

		UnregisterByHandle::Fn as UnregisterByHandle,

		UnregisterByScheme::Fn as UnregisterByScheme,
	},
};

pub(crate) use Components::{

	Components::Fn as Components,

	ComponentsFromObject::Fn as ComponentsFromObject,

	FindURIObject::Fn as FindURIObject,

	ResourceFrom::Fn as ResourceFrom,
};

pub(crate) use Constants::{

	CapabilityFileFolderCopy::Const as CapabilityFileFolderCopy,

	CapabilityFileReadWrite::Const as CapabilityFileReadWrite,

	CapabilityPathCaseSensitive::Const as CapabilityPathCaseSensitive,

	CapabilityReadonly::Const as CapabilityReadonly,

	CapabilityTrash::Const as CapabilityTrash,

	DefaultSideCarIdentifier::Const as DefaultSideCarIdentifier,
};

pub(crate) use Parameters::{

	NumberAt::Fn as NumberAt,

	NumberValue::Fn as NumberValue,

	RegisterFromParams::Fn as RegisterFromParams,

	TextField::Fn as TextField,

	UnregisterFromParams::Fn as UnregisterFromParams,
};
