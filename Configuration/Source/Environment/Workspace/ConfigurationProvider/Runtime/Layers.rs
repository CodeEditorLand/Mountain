//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Layers: scoped configuration layers

/// The five configuration layers, one per scope.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Layers {

	/// Generated model defaults.
	pub Default:Value,

	/// User `settings.json`.
	pub User:Value,

	/// Workspace settings.
	pub Workspace:Value,

	/// Workspace-folder `.vscode/settings.json`.
	pub WorkspaceFolder:Value,

	/// Process-local in-memory overrides.
	pub Memory:Value,
}

impl Layers {

	/// Returns the layer value for `Scope`.
	pub(crate) fn For(&self, Scope:Scope) -> &Value {
		match Scope {
			Scope::Default => &self.Default,

			Scope::User => &self.User,

			Scope::Workspace => &self.Workspace,

			Scope::WorkspaceFolder => &self.WorkspaceFolder,

			Scope::Memory => &self.Memory,
		}
	}

	/// Normalizes every layer once (dotted keys become nested objects).
	pub(crate) fn Normalized(&self) -> Layers {
		Layers {
			Default:NormalizeLayer(&self.Default),

			User:NormalizeLayer(&self.User),

			Workspace:NormalizeLayer(&self.Workspace),

			WorkspaceFolder:NormalizeLayer(&self.WorkspaceFolder),

			Memory:NormalizeLayer(&self.Memory),
		}
	}

	/// Merges every layer in scope precedence:
	/// `Default < User < Workspace < WorkspaceFolder < Memory`.
	pub(crate) fn Merge(&self) -> Value {
		let mut Merged = Map::new();

		for Scope in super::Scope::Precedence {
			MergeLayer(&mut Merged, self.For(*Scope));
		}

		Value::Object(Merged)
	}

	/// Overlays the workspaceFolder layer and the in-memory layer on an
	/// already merged base (the read path: global base + folder + memory).
	pub(crate) fn Overlay(Base:&Value, Folder:&Value, Memory:&Value) -> Value {
		let mut Merged = match Base {
			Value::Object(Object) => Object.clone(),

			_ => Map::new(),
		};

		MergeLayer(&mut Merged, Folder);

		MergeLayer(&mut Merged, Memory);

		Value::Object(Merged)
	}
}

/// Normalizes one layer value: objects become nested settings trees, every
/// other JSON value is returned unchanged.
pub(crate) fn NormalizeLayer(Layer:&Value) -> Value {

	match Layer {
		Value::Object(Object) => Value::Object(NormalizeSettingsTree(Object)),

		Other => Other.clone(),
	}
}

/// Merges one raw layer into the accumulated tree after normalization.
fn MergeLayer(Merged:&mut Map<String, Value>, Layer:&Value) {

	if let Some(Object) = Layer.as_object() {
		MergeSettingsTrees(Merged, &NormalizeSettingsTree(Object));
	}
}

use serde_json::{Map, Value};

use super::{
	super::Loading::{
		MergeSettingsTrees::Fn as MergeSettingsTrees,
		NormalizeSettingsTree::Fn as NormalizeSettingsTree,
	},
	Scope::Scope,
};
