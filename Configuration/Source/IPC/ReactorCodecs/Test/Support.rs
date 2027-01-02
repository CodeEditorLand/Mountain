//! # LibraryMountain::IPC::ReactorCodecs::Test::Support: sample values for shapes
//!
//! ## Contract
//!
//! - `Sample(shape)` builds one JSON value that satisfies `shape`, or `None`
//!   when the shape is uninhabited (`Never`) or an object/record/intersection
//!   combination cannot be merged into one value.
//! - `Valid_Args(method)` builds positional arguments: one sample per non-rest
//!   parameter in declaration order; a rest parameter receives no extra
//!   arguments. Returns `None` when any non-rest parameter has no sample.
//! - `Valid_Named_Args(method)` builds an object keyed by parameter name with
//!   one sample per non-rest parameter; rest parameters are omitted.
//!
//! ## Limits
//!
//! - Test-only helper: samples are minimal values, not a proof of shape
//!   inhabitation. Opaque permissive shapes sample as `null`.

use Reactor::Codec::Shape::Shape;
use serde_json::{Map, Number, Value, json};

use super::super::MethodCodec;

/// Build one JSON value satisfying `Shape`.
pub fn Sample(Shape: &Shape) -> Option<Value> {
	match Shape {
		Shape::Any
		| Shape::Unknown
		| Shape::UnknownNamed(_)
		| Shape::Function(..)
		| Shape::Thenable(_)
		| Shape::Promise(_)
		| Shape::Disposable => Some(Value::Null),

		Shape::Never => None,

		Shape::Null | Shape::Undefined | Shape::Void => Some(Value::Null),

		Shape::Boolean => Some(Value::Bool(true)),

		Shape::Number => Some(json!(1)),

		Shape::String => Some(json!("x")),

		Shape::LiteralString(Text) => Some(json!(Text)),

		Shape::LiteralNumber(Text) => {
			if let Ok(Whole) = Text.parse::<i64>() {
				Some(json!(Whole))
			} else {
				Text.parse::<f64>()
					.ok()
					.and_then(Number::from_f64)
					.map(Value::Number)
			}
		},

		Shape::LiteralBoolean(Flag) => Some(Value::Bool(*Flag)),

		// An empty array satisfies every array shape.
		Shape::Array(_) => Some(json!([])),

		Shape::Tuple(Elements) => {
			let mut Items: Vec<Value> = Vec::with_capacity(Elements.len());

			for Element in Elements {
				Items.push(Sample(Element)?);
			}

			Some(Value::Array(Items))
		},

		Shape::Union(Members) => Members.iter().find_map(Sample),

		Shape::Intersection(Members) => {
			let mut Merged: Map<String, Value> = Map::new();

			let mut Has_Object = false;

			let mut Other: Option<Value> = None;

			for Member in Members {
				match Member {
					Shape::Object(Fields) => {
						Has_Object = true;

						for (Name, Field_Shape, Optional) in Fields {
							match Sample(Field_Shape) {
								Some(Value) => {
									Merged.insert(Name.clone(), Value);
								},

								None if *Optional => {},

								None => return None,
							}
						}
					},

					Shape::Record(_) => {
						Has_Object = true;
					},

					Shape::Any
					| Shape::Unknown
					| Shape::UnknownNamed(_)
					| Shape::Function(..)
					| Shape::Thenable(_)
					| Shape::Promise(_)
					| Shape::Disposable => {},

					Other_Shape => {
						Other = Some(Sample(Other_Shape)?);
					},
				}
			}

			let Candidate = if Has_Object {
				Value::Object(Merged)
			} else {
				Other.unwrap_or(Value::Null)
			};

			if Members.iter().all(|Member| Member.Validate(&Candidate).is_ok())
			{
				Some(Candidate)
			} else {
				None
			}
		},

		Shape::Object(Fields) => {
			let mut Map: Map<String, Value> = Map::new();

			for (Name, Field_Shape, Optional) in Fields {
				match Sample(Field_Shape) {
					Some(Value) => {
						Map.insert(Name.clone(), Value);
					},

					None if *Optional => {},

					None => return None,
				}
			}

			Some(Value::Object(Map))
		},

		// An empty object satisfies every record shape.
		Shape::Record(_) => Some(json!({})),
	}
}

/// Build positional arguments that satisfy `Method`.
pub fn Valid_Args(Method: &MethodCodec) -> Option<Vec<Value>> {
	let mut Args: Vec<Value> = Vec::new();

	for Param in &Method.params {
		if Param.rest {
			break;
		}

		Args.push(Sample(&Param.shape)?);
	}

	Some(Args)
}

/// Build named arguments that satisfy `Method` (rest parameters omitted).
pub fn Valid_Named_Args(Method: &MethodCodec) -> Option<Map<String, Value>> {
	let mut Args: Map<String, Value> = Map::new();

	for Param in &Method.params {
		if Param.rest {
			continue;
		}

		Args.insert(Param.name.clone(), Sample(&Param.shape)?);
	}

	Some(Args)
}

/// Sorted `(name, optional, rest)` summary of a method's parameters.
pub fn Param_Names(Method: &MethodCodec) -> BBTreeMap<String, (bool, bool)> {
	Method
		.params
		.iter()
		.map(|Param| (Param.name.clone(), (Param.optional, Param.rest)))
		.collect()
}

/// Build a JSON object map from `(key, value)` pairs.
pub fn Named_Args(Pairs: &[(&str, Value)]) -> Map<String, Value> {
	let mut Map: Map<String, Value> = Map::new();

	for (Key, Value) in Pairs {
		Map.insert((*Key).to_string(), Value.clone());
	}

	Map
}

use bbtree::unsync::BBTreeMap;