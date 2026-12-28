//! # LibraryMountain::Environment::Core::ObjectOwnership: the process-wide per-object ownership ledger
//!
//! ## Contract
//!
//! - `Objects`: the one process-wide `Hosted::Object::Registry::Registry` keyed
//!   by the stable `<family>:<id>` key from
//!   `Common::ObjectOwnership::Dom::Key`. Every migrated family registers,
//!   updates and disposes its objects here in addition to its existing payload
//!   map; the payload map stays the owner of values, this ledger is the owner
//!   of identity, ownership, lifecycle and DOM association.
//! - `Register`/`Upsert`/`Dispose`/`Dispose_Owner`/`Attach_Dom`/`Detach_Dom`:
//!   family-agnostic wrappers over `Objects`; a refusal is returned to the
//!   caller (the family helper logs it with the rejection code).
//! - `Upsert_Status_Item` / `Dispose_Status_Item`: status item ids are owned by
//!   `extension:<ExtensionIdentifier>` (or `mountain:status-bar` when the
//!   extension id is empty); registration is the contract's `Upsert` policy and
//!   disposal is by the recorded owner.
//! - `Register_Command`: registers a native command id under
//!   `mountain:command`; a duplicate attempt is logged and counted, while the
//!   existing command map keeps its last-writer behavior.
//! - `Audit_Dom`: reports orphan DOM handles (observed but unowned), missing
//!   registered handles and duplicate observed handles; the generated
//!   TypeScript audit uses the same contract on the renderer side.
//!
//! ## Limits
//!
//! - In-memory only; the ledger resets with the process. Extension-host session
//!   resets clear family state through the owning registry, which calls
//!   `Dispose_Owner`/`Clear` for its family.
//! - The ledger records `()` payloads; it never reads or mutates the family's
//!   payload map and never blocks a legacy write on a refusal, so behavior is
//!   preserved while duplicate attempts and ownership violations are visible.

use Hosted::Object::{
	Dom_Audit,
	Entry::Counters,
	Owner::Owner,
	Registry::Registry,
	Rejection::Rejection,
};

/// The one process-wide per-object ownership ledger.
pub static Objects:Registry = Registry::New();

/// Registers a new object exclusively under `Owner`.
///
/// # Errors
///
/// Returns the typed `Hosted::Object::Rejection::Rejection` (duplicate,
/// invalid key or invalid owner) without mutating the family's payload map.
pub fn Register(Family:&str, Id:&str, Owner:&str) -> Result<(), Rejection> {

	Objects.Register(Family, Id, Owner::New(Owner), ()).map(|_| ())
}

/// Registers or replaces an object of the same owner.
///
/// # Errors
///
/// Returns `Rejection::Duplicate` when another owner owns the key and
/// `Rejection::Invalid_Key`/`Rejection::Invalid_Owner` for malformed input.
pub fn Upsert(Family:&str, Id:&str, Owner:&str) -> Result<(), Rejection> {

	Objects.Upsert(Family, Id, Owner::New(Owner), ()).map(|_| ())
}

/// Disposes a registered object when `Owner` is its owner.
///
/// # Errors
///
/// Returns `Rejection::Unknown` for an unregistered key and
/// `Rejection::Not_Owner` for another owner.
pub fn Dispose(Family:&str, Id:&str, Owner:&str) -> Result<(), Rejection> {

	Objects.Dispose(Family, Id, &Owner::New(Owner)).map(|_| ())
}

/// Disposes every object owned by `Owner`; returns how many were removed.
pub fn Dispose_Owner(Owner:&str) -> usize {

	Objects.Dispose_Owner(&Owner::New(Owner))
}

/// Associates a unique DOM handle with a registered object.
///
/// # Errors
///
/// Returns the typed refusal when the object is unknown, the owner does not
/// match, the handle is malformed or another object owns the handle.
pub fn Attach_Dom(
	Family:&str,

	Id:&str,

	Owner:&str,

	Handle:&str,
) -> Result<(), Rejection> {

	Objects.Attach_Dom(Family, Id, &Owner::New(Owner), Handle)
}

/// Removes the DOM handle associated with a registered object.
///
/// # Errors
///
/// Returns `Rejection::Unknown` or `Rejection::Not_Owner`.
pub fn Detach_Dom(
	Family:&str,

	Id:&str,

	Owner:&str,
) -> Result<Option<String>, Rejection> {

	Objects.Detach_Dom(Family, Id, &Owner::New(Owner))
}

/// Returns the owner text of a registered object, if any.
pub fn Owner_Of(Family:&str, Id:&str) -> Option<String> {

	Objects.Owner_Of(Family, Id).map(|Owner| Owner.As_Str().to_string())
}

/// Compares observed DOM handles with the registered associations.
pub fn Audit_Dom(Observed:&[String]) -> Dom_Audit {

	Objects.Audit_Dom(Observed)
}

/// Returns a copy of the ledger lifetime counters.
pub fn Counters() -> Counters { Objects.Counters() }

/// Removes every ledger entry and DOM association.
pub fn Clear() -> usize { Objects.Clear() }

/// The owner of a status bar entry owned by `ExtensionIdentifier`.
pub fn Status_Owner(ExtensionIdentifier:&str) -> String {

	let Trimmed = ExtensionIdentifier.trim();

	if Trimmed.is_empty() {
		"mountain:status-bar".to_string()
	} else {
		format!("extension:{Trimmed}")
	}
}

/// Upserts the ownership record of a status bar entry.
pub fn Upsert_Status_Item(EntryIdentifier:&str, ExtensionIdentifier:&str) {

	let Owner = Status_Owner(ExtensionIdentifier);

	if let Err(Cause) = Upsert(
		Common::Generated::ObjectOwnership::StatusItem,

		EntryIdentifier,

		&Owner,
	) {
		crate::dev_log!(
			"object-ownership",

			"[ObjectOwnership] status item `{}` refused: {} ({})",

			EntryIdentifier,

			Cause,

			Cause.Code()
		);
	}
}

/// Disposes the ownership record of a status bar entry.
///
/// The entry's extension identifier is optional: when the payload entry is
/// already gone, the ledger's recorded owner is used. An absent record is a
/// no-op so disposal of an entry created before the ledger existed still
/// preserves behavior.
pub fn Dispose_Status_Item(
	EntryIdentifier:&str,

	ExtensionIdentifier:Option<&str>,
) {

	let Family = Common::Generated::ObjectOwnership::StatusItem;

	let Recorded = Objects.Owner_Of(Family, EntryIdentifier);

	let Some(Recorded) = Recorded else {
		return;
	};

	let Expected = ExtensionIdentifier.map(Status_Owner);

	let Owner = match Expected {
		Some(Expected) if Expected == Recorded.As_Str() => Recorded,

		Some(Expected) => {
			crate::dev_log!(
				"object-ownership",

				"[ObjectOwnership] status item `{}` disposal owner mismatch: recorded {} attempted {}",

				EntryIdentifier,

				Recorded.As_Str(),

				Expected
			);

			Recorded
		},

		None => Recorded,
	};

	if let Err(Cause) = Objects.Dispose(Family, EntryIdentifier, &Owner) {
		crate::dev_log!(
			"object-ownership",

			"[ObjectOwnership] status item `{}` disposal refused: {} ({})",

			EntryIdentifier,

			Cause,

			Cause.Code()
		);
	}
}

/// Registers a native command id under `mountain:command`.
pub fn Register_Command(Command:&str) {

	if let Err(Cause) = Register(
		Common::Generated::ObjectOwnership::Command,

		Command,

		"mountain:command",
	) {
		crate::dev_log!(
			"object-ownership",

			"[ObjectOwnership] command `{}` registration refused: {} ({})",

			Command,

			Cause,

			Cause.Code()
		);
	}
}

/// Disposes a native command id owned by `mountain:command`.
pub fn Dispose_Command(Command:&str) {

	if let Err(Cause) = Dispose(
		Common::Generated::ObjectOwnership::Command,

		Command,

		"mountain:command",
	) {
		crate::dev_log!(
			"object-ownership",

			"[ObjectOwnership] command `{}` disposal refused: {} ({})",

			Command,

			Cause,

			Cause.Code()
		);
	}
}
