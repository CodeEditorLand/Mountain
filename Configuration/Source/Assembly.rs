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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Mountain implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New("IPC", Division::Exchange, "Route", "message", "channel"),
		Material::New(
			"ApplicationState",
			Division::Continuity,
			"Replicate",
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
			"Bind",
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
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Mountain's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Mountain",
		&Materials(),
		&["clock", "filesystem"],
		&["editor-host"],
	)
}

/// Fold Mountain's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
