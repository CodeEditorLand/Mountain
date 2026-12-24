//! # Lowering::Lower: deserialise one projection and lower it.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream as Token;
use crate::Model::Operation::Kind::Enum as Kind;
use crate::Model::Shape::Projection::Struct as Projection;
use super::Contract::Schema::Const as SCHEMA;
use super::Type::One::Fn as One;
use super::Type::Snake::Fn as Snake;

/// Deserialise one projection and lower it.
pub(crate) fn Fn(JSON:&str) -> Result<Token, String> {
	let Projection:Projection = serde_json::from_str(JSON)
		.map_err(|Error| format!("projection is not valid JSON: {Error}"))?;

	match Projection.Schema.as_str() {
		SCHEMA => {},

		Other => {
			return Err(format!(
				"projection schema `{Other}` is not `{SCHEMA}`"
			));
		},
	}

	let mut Seen:BBTreeMap<String, usize> = BBTreeMap::new();

	for Each in &Projection.Module.Type {
		for One in &Each.Operation {
			if matches!(One.Kind, Kind::Static) {
				*Seen.entry(Snake(&One.Name)).or_insert(0) += 1;
			}
		}
	}

	let Collide:BBTreeSet<String> = Seen
		.into_iter()
		.filter(|(_, Count)| *Count > 1)
		.map(|(Name, _)| Name)
		.collect();

	let mut Out = Token::new();

	for Each in &Projection.Module.Type {
		Out.extend(One(Each, &Projection.Module.Type, &Collide)?);
	}

	Ok(Out)
}
