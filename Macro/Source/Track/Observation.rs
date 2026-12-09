//! # Track::Observation: the derived model as an export
//!
//! ## What this is
//!
//! Serialises one derived model into the shape the shared contract names
//! `TrackObservation/v1`: the producer, the source inputs with their content
//! digests, the domains, the bindings, the findings and the outstanding
//! demands.
//!
//! ## Why it exists
//!
//! The build script may materialise local code, but it must not write files
//! into another Element. An export is a separate, explicit act: a person or a
//! parent build runs the command and hands Maintain the result. Maintain does
//! the cross-Element join; Mountain only states what its own source says.
//!
//! ## What it refuses
//!
//! - An unverifiable source claim: every input carries a content digest, so a
//!   consumer can tell whether the observation still describes the tree.
//! - A silent absence: a missing input file is an error, never an omitted row.
//! - An inferred authority: `NoLocalCheckObserved` is reported as it is, and
//!   the missing qualification becomes a demand rather than an assumption.

use std::path::Path;

use serde_json::{Value, json};

use super::Record;

/// The schema this export is written against.
pub const SCHEMA:&str = "TrackObservation/v1";

/// One model as an export.
pub fn Fn(Root:&Path, Model:&Record::Struct) -> Result<String, String> {
	let Input = Model
		.Input
		.iter()
		.map(|Each| {
			let Path = Root.join(Each);

			let Bytes = std::fs::read(&Path)
				.map_err(|Error| format!("{}: {Error}", Path.display()))?;

			Ok(json!({
				"Locator": Each,
				"Bytes": Bytes.len(),
				"Digest": Digest(&Bytes),
			}))
		})
		.collect::<Result<Vec<Value>, String>>()?;

	let Domain:Vec<Value> = Model
		.Domain
		.iter()
		.map(|Each| {
			json!({
				"Name": Each.Name,
				"Order": Each.Order,
				"Declining": Each.Declining,
				"Extraction": Each.Extraction,
				"Enumeration": Each.Enumeration,
				"Operation": Each.Operation.len(),
				"Unimplemented": Each.Unimplemented,
				"Unclaimed": Each.Unclaimed,
			})
		})
		.collect();

	let mut Binding:Vec<Value> = Vec::new();

	for Each in &Model.Provider {
		Binding.push(json!({
			"Namespace": "Track.Registration",
			"Wire": Each.Wire,
			"Operation": Each.Provider,
			"Handler": Each.Realization,
		}));
	}

	for Each in &Model.Delegate {
		Binding.push(json!({
			"Namespace": "Vine.CocoonService",
			"Wire": Each.Name,
			"Request": Each.Request,
			"Response": Each.Response,
			"Shape": Each.Kind,
			"Handler": Each.Call,
		}));
	}

	let Finding:Vec<Value> = Model
		.Finding
		.iter()
		.map(|Each| {
			json!({
				"Kind": Each.Kind,
				"Domain": Each.Domain,
				"Subject": Each.Subject,
				"Detail": Each.Detail,
			})
		})
		.collect();

	let mut Demand:Vec<Value> = Vec::new();

	for Each in &Model.Finding {
		match Each.Kind.as_str() {
			"NoLocalCheckObserved" => {
				Demand.push(json!({
					"Family": "Operation.Authority",
					"Key": format!("FileSystem.Stat/{}", Each.Subject),
					"Reason": "no check was observed in this atom; the caller's admission is unqualified",
				}));
			},

			"Unresolved" => {
				Demand.push(json!({
					"Family": "Track.Reachability",
					"Key": format!("{}/{}", Each.Domain, Each.Subject),
					"Reason": "an earlier domain claims an unreadable set and does not decline",
				}));
			},

			_ => {},
		}
	}

	let Representation = match crate::Protocol::Encoding::Fn(Root) {
		Ok(Each) => {
			json!({
				"IStat": {
					"Source": crate::Protocol::Encoding::SOURCE,
					"Field": Each,
				},
			})
		},

		Err(Each) => return Err(Each.join("\n")),
	};

	let Value = json!({
		"Schema": SCHEMA,
		"Producer": format!("Mountain+Macro/{}", env!("CARGO_PKG_VERSION")),
		"Input": Input,
		"Domain": Domain,
		"Binding": Binding,
		"Representation": Representation,
		"Finding": Finding,
		"Demand": Demand,
	});

	serde_json::to_string_pretty(&Value)
		.map_err(|Each| format!("the observation is not serialisable: {Each}"))
}

/// The SHA-256 of one file's contents, lowercase hex.
fn Digest(Bytes:&[u8]) -> String {
	use sha2::{Digest as _, Sha256};

	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	hex::encode(Hasher.finalize())
}
