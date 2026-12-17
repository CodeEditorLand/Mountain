//! # Mountain::Assembly: the Mountain Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Mountain: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Mountain into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

use Backplane::{Backplane as Graph_Type, Connection, Edge, Node};
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Mountain implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New("IPC", Division::Exchange, "Route", "message", "channel"),
		Material::New(
			"ApplicationState",
			Division::Continuity,
			"Record",
			"state",
			"snapshot",
		),
		Material::New(
			"Environment",
			Division::Formation,
			"Resolve",
			"name",
			"value",
		),
		Material::New("RunTime", Division::Motion, "Invoke", "call", "result"),
		Material::New(
			"RPC",
			Division::Exchange,
			"Deliver",
			"request",
			"response",
		),
		Material::New(
			"ProcessManagement",
			Division::Motion,
			"Invoke",
			"command",
			"process",
		),
		Material::New(
			"FileSystem",
			Division::Archive,
			"Index",
			"path",
			"entry",
		),
		Material::New(
			"ExtensionManagement",
			Division::Formation,
			"Compose",
			"parts",
			"extension",
		),
		Material::New(
			"Editor",
			Division::Notation,
			"Encode",
			"document",
			"text",
		),
		Material::New(
			"Workspace",
			Division::Archive,
			"Index",
			"root",
			"workspace",
		),
	]
}

/// The Division/Operation address of each material Mountain implements.
pub fn Addresses() -> Vec<String> {
	Materials().iter().filter_map(|Each| Each.Address()).collect()
}

/// Mountain's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	let mut Out = Declaration_Type::New("Mountain");

	for Each in Materials() {
		Out.Material(&Each.Name);
	}

	Out.Require("clock").Require("filesystem").Provide("editor-host");

	Out
}

/// Fold Mountain's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let mut Nodes = vec![Node::Assembly("Mountain".to_string())];

	let mut Connections = Vec::new();

	for Each in Materials() {
		Each.Check()?;

		Nodes.push(Node::Material(Each.Name.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Mountain".to_string()),
			Edge::Uses,
			Node::Material(Each.Name),
		));
	}

	let Declaration = Declaration();

	for Key in &Declaration.Requires {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Mountain".to_string()),
			Edge::Requires,
			Node::Provider(Key.clone()),
		));
	}

	for Key in &Declaration.Provides {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Mountain".to_string()),
			Edge::Provides,
			Node::Provider(Key.clone()),
		));
	}

	let Out = Graph_Type::Fold(Nodes, Connections)
		.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}