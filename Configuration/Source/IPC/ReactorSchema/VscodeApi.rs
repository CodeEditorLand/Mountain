//! # LibraryMountain::IPC::ReactorSchema::VscodeApi: descriptors from `vscode-api.json`
//!
//! ## Contract
//!
//! - Every row of the embedded `vscode-api.json` array with a non-empty `Key`
//!   becomes a descriptor with id = `Key`, plane and mechanism from the row
//!   `Plane`/`Mechanism` labels, namespace = text before the first `.`, name =
//!   text after the last `.`, signature = `Signature::Parse(Signature)`.
//! - The contract is `Contract::Event()` when the parsed return kind is `Event`
//!   or the name starts with `onDid`, otherwise
//!   `Contract::Request().cancellable(true)`.
//! - Provider and source are the row `Provider` and `Source` strings verbatim;
//!   capability and fallback stay `None`.
//!
//! ## Limits
//!
//! - Malformed embedded JSON yields zero rows; tests pin the live count.
//! - Mutability is not inferred from the method name, so non-event rows keep
//!   the conservative request contract.

use std::collections::BTreeMap;

use Reactor::{
	Routing::Contract,
	Schema::{Descriptor, Mechanism, Plane, ReturnKind, Signature},
};

use super::{Facts, Merge::Merge};

/// Register every `vscode-api.json` row into `Into` (first id wins).
pub fn Collect(Into:&mut BTreeMap<String, Descriptor>) {

	for Row in Facts::Rows(Facts::VSCODE_API) {
		let Key = Facts::Text(&Row, "Key");

		if Key.is_empty() {
			continue;
		}

		let (Namespace, Name) = Split_Key(&Key);

		let Signature = Signature::Parse(&Facts::Text(&Row, "Signature"));

		let Contract = if Signature.return_kind == ReturnKind::Event
			|| Name.starts_with("onDid")

		{
			Contract::Event()
		} else {
			Contract::Request().cancellable(true)
		};

		Merge(
			Into,

			Descriptor {
				id:Key,
				plane:Plane::From_Label(&Facts::Text(&Row, "Plane")),
				mechanism:Mechanism::From_Label(&Facts::Text(
					&Row,

					"Mechanism",
				)),
				namespace:Namespace,
				name:Name,
				signature:Some(Signature),
				contract:Contract,
				capability:None,
				fallback:None,
				provider:Facts::Text(&Row, "Provider"),
				source:Facts::Text(&Row, "Source"),
			},
		);
	}
}

/// Split a dotted key at the first `.` for the namespace and the last `.` for
/// the name.
pub fn Split_Key(Key:&str) -> (String, String) {

	let Namespace = match Key.find('.') {
		Some(Dot) => Key[..Dot].to_string(),

		None => String::new(),
	};

	let Name = match Key.rfind('.') {
		Some(Dot) => Key[Dot + 1..].to_string(),

		None => Key.to_string(),
	};

	(Namespace, Name)
}
