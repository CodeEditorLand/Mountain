//! # Track::Observation: the derived model as an export
//!
//! ## Contract
//!
//! - `SCHEMA`: the schema name this export is written against.
//! - `Fn(Root, Model, Upstream) -> Result<String, String>`: serialises one
//!   derived model as `TrackObservation/v1` JSON - producer, inputs with size
//!   and SHA-256 digest, domains, bindings, findings, demands, and the channel,
//!   contract, dispatch, event, feature, file type, policy, priority, lifetime,
//!   lookup and representation sections.
//! - `MUST` give every input its content digest, and fail rather than omit a
//!   row when an input file is missing (mechanism: `Result` + `?`).
//! - Refuses a capability, codec, encoding, contract or channel derivation
//!   error by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The `FileType`, `Dispatch`, `Feature`, `Policy`, `Event` and `Priority`
//!   sections degrade to `{"State": "Unavailable"}` instead of failing the
//!   export.
//! - The `Contract` and `Channel` sections are `Unavailable` when their source
//!   file is absent, and the capability section demands reconciliation when no
//!   Editor path was supplied.
//! - `NoLocalCheckObserved` and `Unresolved` findings become demands; other
//!   finding kinds are only listed.
//!
//! Implementation detail: `Digest` is private and used by `Fn` alone.

use std::path::Path;

use serde_json::{Value, json};

use super::Record;

/// The schema this export is written against.
pub const SCHEMA:&str = "TrackObservation/v1";

/// One model as an export.
pub fn Fn(
	Root:&Path,

	Model:&Record::Struct,

	Upstream:Option<&Path>,
) -> Result<String, String> {
	let Input = Model
		.Input
		.iter()
		.map(|Each| {
			let Path = Root.join(Each);

			let Bytes = std::fs::read(&Path)
				.map_err(|Error| format!("{}: {Error}", Path.display()))?;

			Ok(json!({
				"Bytes": Bytes.len(),
				"Digest": Digest(&Bytes),
				"Locator": Each,
			}))
		})
		.collect::<Result<Vec<Value>, String>>()?;

	let Domain:Vec<Value> = Model
		.Domain
		.iter()
		.map(|Each| {
			json!({
				"Declining": Each.Declining,
				"Enumeration": Each.Enumeration,
				"Extraction": Each.Extraction,
				"Name": Each.Name,
				"Operation": Each.Operation.len(),
				"Order": Each.Order,
				"Unclaimed": Each.Unclaimed,
				"Unimplemented": Each.Unimplemented,
			})
		})
		.collect();

	let mut Binding:Vec<Value> = Vec::new();

	// The upstream identity is resolved only when the caller names the pinned
	// Editor: a build without it cannot answer, and says so instead of
	// guessing.
	let Capability = match Upstream {
		Some(Editor) => {
			Some(
				crate::Protocol::Capability::Fn(Editor, &Model.Provider)
					.map_err(|Each| Each.join("\n"))?,
			)
		},

		None => None,
	};

	let mut Shape:Vec<Value> = Vec::new();

	// The codec is what the handler actually reads, so a binding states both
	// what it represents and what it accepts.
	let Codec =
		crate::Protocol::Codec::Fn(Root).map_err(|Each| Each.join("\n"))?;

	// The handler's own file and digest: a binding that names a symbol without
	// the revision it was read from cannot be checked after the tree moves.
	let HandlerSource = {
		let Path = Root.join(crate::Protocol::Codec::SOURCE);

		let Bytes = std::fs::read(&Path)
			.map_err(|Each| format!("{}: {Each}", Path.display()))?;

		json!({
			"Digest": Digest(&Bytes),
			"Path": crate::Protocol::Codec::SOURCE,
		})
	};

	for Each in &Model.Provider {
		let Resolved = Capability
			.as_ref()
			.and_then(|Rows| Rows.iter().find(|One| One.Wire == Each.Wire));

		let mut Row = json!({
			"Codec": &Codec,
			"Handler": Each.Realization,
			"HandlerSource": &HandlerSource,
			"Namespace": "Track.Registration",
			"Operation": Each.Provider,
			"Wire": Each.Wire,
		});

		match Resolved {
			Some(Found) => {
				Row["Semantic"] = json!(Found.API);

				Row["Evidence"] = json!(Found.Evidence);

				match (&Found.API, Upstream) {
					(Some(Method), Some(Editor)) => {
						match crate::Protocol::Capability::Parameter(
							Editor, Method,
						) {
							Ok(Parameter) => {
								// The wire forwards a selector, a provider, the
								// extension and an options bag. Anything beyond
								// the first two has to travel inside `options`,
								// which this derivation cannot establish.
								match Parameter.len() > 2 {
									true => {
										Shape.push(json!({
											"Family": "Protocol.Capability.Shape",
											"Key": format!("Track.Registration/{}", Each.Wire),
											"Reason": format!(
												"`{Method}` declares {} parameters ({}); the wire carries selector and provider, so the remainder is qualified only if the extension host places it in `options`",

												Parameter.len(),

												Parameter.join(", ")
											),
										}));
									},

									false => {},
								}

								Row["Parameter"] = json!(Parameter);
							},

							Err(_) => {},
						}
					},

					_ => {},
				}
			},

			None => {},
		}

		Binding.push(Row);
	}

	for Each in &Model.Delegate {
		Binding.push(json!({
			"Handler": Each.Call,
			"Namespace": "Vine.CocoonService",
			"Request": Each.Request,
			"Response": Each.Response,
			"Shape": Each.Kind,
			"Wire": Each.Name,
		}));
	}

	let Finding:Vec<Value> = Model
		.Finding
		.iter()
		.map(|Each| {
			json!({
				"Detail": Each.Detail,
				"Domain": Each.Domain,
				"Kind": Each.Kind,
				"Subject": Each.Subject,
			})
		})
		.collect();

	let mut Demand:Vec<Value> = Vec::new();

	Demand.extend(Shape);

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

	match &Capability {
		Some(Rows) => {
			for Each in Rows {
				match Each.API.is_none() {
					true => {
						Demand.push(json!({
							"Family": "Protocol.Capability",
							"Key": format!("Track.Registration/{}", Each.Wire),
							"Reason": "no unique upstream extension-API method was found for this provider kind",
						}));
					},

					false => {},
				}
			}
		},

		None => {
			Demand.push(json!({
				"Family": "Protocol.Capability",
				"Key": "Track.Registration/*",
				"Reason": "the pinned Editor was not supplied, so no registration was reconciled against its upstream API",
			}));
		},
	}

	let Representation = match crate::Protocol::Encoding::Fn(Root) {
		Ok(Each) => {
			json!({
				"IStat": {
					"Field": Each,
					"Source": crate::Protocol::Encoding::SOURCE,
				},
			})
		},

		Err(Each) => return Err(Each.join("\n")),
	};

	// A registration's lifetime is not the same as its handler's: if no domain
	// claims an unregistration method, every registration made over the wire is
	// retained for the life of the process.
	let Disposal =
		Model.Domain.iter().flat_map(|Each| Each.Operation.iter()).find(
			|Each| {
				let Lower = Each.to_lowercase();

				Lower.contains("unregister") && Lower.contains("provider")
			},
		);

	let Lifetime = match Disposal {
		Some(Each) => json!({ "Disposal": "Wire", "Method": Each }),

		None => {
			json!({
				"Disposal": "Process",
				"Reason": "no Track domain claims a method that unregisters a provider",
			})
		},
	};

	// The caller's declaration is a sibling checkout, so its absence degrades
	// the export rather than failing it.
	let Contract = match Root.join(crate::Protocol::Contract::SOURCE).exists() {
		true => {
			match crate::Protocol::Contract::Fn(Root, &Model.Provider) {
				Ok((MountainOnly, CallerOnly)) => {
					for Each in &MountainOnly {
						Demand.push(json!({
							"Family": "Protocol.Contract",
							"Key": Each,
							"Reason": "Mountain declares this wire and the caller's extension-API surface does not",
						}));
					}

					json!({
						"CallerOnly": CallerOnly,
						"MountainOnly": MountainOnly,
						"Source": crate::Protocol::Contract::SOURCE,
					})
				},

				Err(Each) => return Err(Each.join("\n")),
			}
		},

		false => {
			json!({
				"Source": crate::Protocol::Contract::SOURCE,
				"State": "Unavailable",
			})
		},
	};

	let Lookup:Vec<Value> = match &Capability {
		Some(Rows) => {
			Rows.iter()
				.filter(|Each| Each.API.is_none())
				.map(|Each| {
					let Stem = Each
						.Kind
						.strip_suffix('s')
						.unwrap_or(Each.Kind.as_str());

					let mut Query = vec![
						format!("{}Provider", Each.Kind),
						format!("{Stem}Provider"),
						format!("Document{}Provider", Each.Kind),
					];

					// A kind that is already singular produces the same query
					// twice; the inventory states each spelling once.
					Query.dedup();

					json!({
						"Found": false,
						"Path": crate::Protocol::Capability::SURFACE,
						"Query": Query,
					})
				})
				.collect()
		},

		None => Vec::new(),
	};

	// The channel namespace and the Track namespace are different surfaces; the
	// report states both, and the intersection, rather than joining them.
	let Channel = match Root.join(crate::Protocol::Channel::SOURCE).exists() {
		true => {
			let Operation:Vec<String> = Model
				.Domain
				.iter()
				.flat_map(|Each| Each.Operation.iter())
				.cloned()
				.collect();

			match crate::Protocol::Channel::Shared(Root, &Operation) {
				Ok((Declared, Shared)) => {
					json!({
						"Declared": Declared,
						"SharedWithTrack": Shared,
						"Source": crate::Protocol::Channel::SOURCE,
					})
				},

				Err(Each) => return Err(Each.join("\n")),
			}
		},

		false => {
			json!({
				"Source": crate::Protocol::Channel::SOURCE,
				"State": "Unavailable",
			})
		},
	};

	// The type bits are an external contract, so the declared values travel
	// with the export instead of living only inside the encoder.
	let FileType = match Upstream {
		Some(Editor) => {
			match crate::Protocol::FileType::Fn(Editor) {
				Ok(Each) => {
					json!(
						Each.iter()
							.map(
								|One| json!({ "Name": One.Name, "Value": One.Value })
							)
							.collect::<Vec<_>>()
					)
				},

				Err(_) => json!({ "State": "Unavailable" }),
			}
		},

		None => json!({ "State": "Unavailable" }),
	};

	// The dispatch and the feature gates are derivations of their own; an
	// export that omitted them would be a record of the model rather than of
	// the tree.
	let Dispatch = match crate::Protocol::Dispatch::Fn(Root) {
		Ok(Each) => json!({ "Count": Each.len() }),

		Err(_) => json!({ "State": "Unavailable" }),
	};

	let Feature = match crate::Protocol::Feature::UndeclaredAt(Root) {
		Ok(Each) => {
			json!(
				Each.iter()
					.map(
						|One| json!({ "Line": One.Line, "Name": One.Name, "Source": One.Source })
					)
					.collect::<Vec<_>>()
			)
		},

		Err(_) => json!({ "State": "Unavailable" }),
	};

	let Policy = match crate::Protocol::Policy::Fn(Root) {
		Ok(Each) => {
			json!(
				Each.iter()
					.map(|One| {
						json!({
							"Call": One.Call,
							"Line": One.Line,
							"Owner": One.Owner,
							"Source": One.Source,
							"Value": One.Value,
						})
					})
					.collect::<Vec<_>>()
			)
		},

		Err(_) => json!({ "State": "Unavailable" }),
	};

	let Event = match crate::Protocol::Event::Missing(Root) {
		Ok((Undeclared, Unemitted)) => {
			json!({
				"Declared": crate::Protocol::Event::Declared(Root).map(|Each| Each.len()).unwrap_or(0),
				"Emitted": crate::Protocol::Event::Emitted(Root).map(|Each| Each.len()).unwrap_or(0),
				"Registry": crate::Protocol::Event::REGISTRY,
				"Undeclared": Undeclared,
				"Unemitted": Unemitted,
			})
		},

		Err(_) => json!({ "State": "Unavailable" }),
	};

	let Priority = match crate::Protocol::Priority::Fn(Root) {
		Ok(Each) => {
			json!(
				Each.iter()
					.map(
						|One| json!({ "Lane": One.Lane, "Method": One.Method })
					)
					.collect::<Vec<_>>()
			)
		},

		Err(_) => json!({ "State": "Unavailable" }),
	};

	// The reconciliations are published as data; these say they are outstanding
	// work, so a consumer reads a request rather than a table to interpret.
	match Channel["Declared"].as_u64() {
		Some(Declared) => {
			let Dispatched = Dispatch["Count"].as_u64().unwrap_or(0);

			Demand.push(json!({
				"Family": "Protocol.Wire",
				"Key": "Channel/*",
				"Reason": format!(
					"{Dispatched} dispatch arms against {Declared} declared channels: the two sets are not reconciled and which side is authoritative is a product decision"
				),
			}));
		},

		None => {},
	}

	match Event["Undeclared"].as_array() {
		Some(Undeclared) => {
			let Emitted = Event["Emitted"].as_u64().unwrap_or(0);

			let Declared = Event["Declared"].as_u64().unwrap_or(0);

			Demand.push(json!({
				"Family": "Protocol.Event",
				"Key": "SkyEvent/*",
				"Reason": format!(
					"{Declared} declared and {Emitted} emitted: {} emitted without a declaration and {} declared without an emission, so the two surfaces are not reconciled",

					Undeclared.len(),

					Event["Unemitted"].as_array().map(|Each| Each.len()).unwrap_or(0)
				),
			}));
		},

		None => {},
	}

	match Priority.as_array() {
		Some(Lanes) => {
			Demand.push(json!({
				"Family": "Operation.Scheduling",
				"Key": "EchoAction.Priority/*",
				"Reason": format!(
					"{} explicit lanes; every other Track operation takes `Normal` by fallthrough, which is a scheduling decision made by omission",

					Lanes.len()
				),
			}));
		},

		None => {},
	}

	let Value = json!({
		"Binding": Binding,
		"Channel": Channel,
		"Contract": Contract,
		"Demand": Demand,
		"Dispatch": Dispatch,
		"Domain": Domain,
		"Event": Event,
		"Feature": Feature,
		"FileType": FileType,
		"Finding": Finding,
		"Input": Input,
		"Lifetime": Lifetime,
		"Lookup": Lookup,
		"Policy": Policy,
		"Priority": Priority,
		"Producer": format!("Mountain+Lower/{}", env!("CARGO_PKG_VERSION")),
		"Representation": Representation,
		"Schema": SCHEMA,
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
