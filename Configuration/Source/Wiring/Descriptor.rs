//! # LibraryMountain::Wiring::Descriptor: canonical Container rows for the $executeCommand wiring graph
//!
//! ## Contract
//!
//! - `NodeRow = Row<WiringNodeKind>` (Body `NodeFields { ID, Kind:
//!   NodeKind::Enum, Name }`) and `EdgeRow = Row<WiringEdgeKind>` (Body
//!   `EdgeFields { From, To, Kind: EdgeKind::Enum }`) are the one canonical
//!   declaration of the wiring graph: node names and edge endpoints exist once
//!   here; `Wiring::Constants::Graph` re-exports the name constants,
//!   `Wiring::Node::*::Fn()` builds shared Compositional vocabulary nodes from
//!   those constants, and `Wiring::Topology::{Nodes, Connections}` project the
//!   canonical rows to the shared Compositional graph vocabulary
//!   (`Vocabulary_Nodes`/`Vocabulary_Connections`).
//! - `Atlas_Text()` renders the checked-in `AtlasNodes::NODES` projection from
//!   the canonical rows (root line, one `GraphNode` line per node row, one
//!   `GraphEdge` line per edge row); the Wiring Atlas test asserts the
//!   checked-in constant equals this projection.
//! - Closed families `NodeKind` (Invocation, Operation, Binding, Capability,
//!   Guard) and `EdgeKind` (Uses, Binds, Requires, Guards) are declared through
//!   the shared closed-family macro; no stringly node/edge kind exists.
//! - `MUST` keep node names using `.` separators because `Node::Check` refuses
//!   `:` and `|`.
//!
//! ## Limits
//!
//! - Declaration and projection only:
//!   `Compositional::Graph::Structure::Connective` remains the one
//!   fold/validate/digest owner; runtime dispatch does not read the graph.

use Common::Notice::Row;

Common::Notice::Define_Closed_Module!(
	NodeKind, Invocation, Operation, Binding, Capability, Guard
);

Common::Notice::Define_Closed_Module!(EdgeKind, Uses, Binds, Requires, Guards);

impl NodeKind::Enum {
	/// Atlas `GraphKind` attribute label of one node kind.
	pub const fn Label(self) -> &'static str {
		match self {
			NodeKind::Enum::Invocation => "invocation",

			NodeKind::Enum::Operation => "operation",

			NodeKind::Enum::Binding => "binding",

			NodeKind::Enum::Capability => "capability",

			NodeKind::Enum::Guard => "guard",
		}
	}
}

/// Typed body of one wiring graph node row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeFields {
	/// Atlas node id segment (`Mountain.Wiring.Node.<ID>`).
	pub ID: &'static str,

	/// Closed node kind.
	pub Kind: NodeKind::Enum,

	/// Graph node name (`Node::Key`).
	pub Name: &'static str,
}

/// Canonical Container subject kind for one wiring graph node row.
Common::Define_Notice_Kind!(WiringNodeKind, "WiringNode", NodeFields);

/// One wiring graph node: canonical `Container<WiringNodeKind>` row.
pub type NodeRow = Row<WiringNodeKind>;

/// Typed body of one wiring graph edge row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeFields {
	/// Source graph node name.
	pub From: &'static str,

	/// Destination graph node name.
	pub To: &'static str,

	/// Closed edge relation kind.
	pub Kind: EdgeKind::Enum,
}

/// Canonical Container subject kind for one wiring graph edge row.
Common::Define_Notice_Kind!(WiringEdgeKind, "WiringEdge", EdgeFields);

/// One wiring graph edge: canonical `Container<WiringEdgeKind>` row.
pub type EdgeRow = Row<WiringEdgeKind>;

/// Graph node name of the `$executeCommand` tile invocation.
pub const NAME_TILE:&str =
	crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::Contract::TILE::Const;

/// Graph node name of the RPC family resolver.
pub const NAME_FAMILY: &str = "Mountain.RPC.Family.Resolve";

/// Graph node name of the RPC method dispatcher.
pub const NAME_DISPATCH: &str = "Mountain.RPC.Dispatch.Resolve_Method";

/// Graph node name of the generated gap table.
pub const NAME_GAPS: &str = "Generated.RPC.GAPS";

/// Graph node name of the generated handler table.
pub const NAME_HANDLERS: &str = "Generated.RPC.HANDLERS";

/// Graph node name of the generated method table.
pub const NAME_METHODS: &str = "Generated.RPC.METHODS";

/// Graph node name of the generated dispatch table.
pub const NAME_DISPATCH_TABLE: &str = "Generated.RPC.DISPATCH";

/// Graph node name of the generated surface contract.
pub const NAME_CONTRACT: &str = "Generated.Index.Contract.Surface";

/// Graph node name of the `Surface_Generated` feature gate.
pub const NAME_GATE: &str = "Surface_Generated";

/// Every declared wiring graph node, in declaration order.
pub const NODES: &[NodeFields] = &[
	NodeFields {
		ID: "Tile",

		Kind: NodeKind::Enum::Invocation,

		Name: NAME_TILE,
	},
	NodeFields {
		ID: "Family",

		Kind: NodeKind::Enum::Operation,

		Name: NAME_FAMILY,
	},
	NodeFields {
		ID: "Dispatcher",

		Kind: NodeKind::Enum::Operation,

		Name: NAME_DISPATCH,
	},
	NodeFields { ID: "Gaps", Kind: NodeKind::Enum::Binding, Name: NAME_GAPS },
	NodeFields {
		ID: "Handlers",

		Kind: NodeKind::Enum::Binding,

		Name: NAME_HANDLERS,
	},
	NodeFields {
		ID: "Methods",

		Kind: NodeKind::Enum::Binding,

		Name: NAME_METHODS,
	},
	NodeFields {
		ID: "Dispatch",

		Kind: NodeKind::Enum::Binding,

		Name: NAME_DISPATCH_TABLE,
	},
	NodeFields {
		ID: "Contract",

		Kind: NodeKind::Enum::Capability,

		Name: NAME_CONTRACT,
	},
	NodeFields { ID: "Gate", Kind: NodeKind::Enum::Guard, Name: NAME_GATE },
];

/// Every declared wiring graph edge, in declaration order.
pub const EDGES: &[EdgeFields] = &[
	EdgeFields { From: NAME_TILE, To: NAME_FAMILY, Kind: EdgeKind::Enum::Uses },
	EdgeFields {
		From: NAME_FAMILY,

		To: NAME_DISPATCH,

		Kind: EdgeKind::Enum::Uses,
	},
	EdgeFields {
		From: NAME_TILE,

		To: NAME_CONTRACT,

		Kind: EdgeKind::Enum::Binds,
	},
	EdgeFields {
		From: NAME_DISPATCH,

		To: NAME_GAPS,

		Kind: EdgeKind::Enum::Requires,
	},
	EdgeFields {
		From: NAME_DISPATCH,

		To: NAME_HANDLERS,

		Kind: EdgeKind::Enum::Requires,
	},
	EdgeFields {
		From: NAME_DISPATCH,

		To: NAME_METHODS,

		Kind: EdgeKind::Enum::Requires,
	},
	EdgeFields {
		From: NAME_DISPATCH,

		To: NAME_DISPATCH_TABLE,

		Kind: EdgeKind::Enum::Requires,
	},
	EdgeFields { From: NAME_GATE, To: NAME_TILE, Kind: EdgeKind::Enum::Guards },
	EdgeFields {
		From: NAME_GATE,

		To: NAME_FAMILY,

		Kind: EdgeKind::Enum::Guards,
	},
	EdgeFields {
		From: NAME_GATE,

		To: NAME_DISPATCH,

		Kind: EdgeKind::Enum::Guards,
	},
	EdgeFields { From: NAME_GATE, To: NAME_GAPS, Kind: EdgeKind::Enum::Guards },
	EdgeFields {
		From: NAME_GATE,

		To: NAME_HANDLERS,

		Kind: EdgeKind::Enum::Guards,
	},
	EdgeFields {
		From: NAME_GATE,

		To: NAME_METHODS,

		Kind: EdgeKind::Enum::Guards,
	},
	EdgeFields {
		From: NAME_GATE,

		To: NAME_DISPATCH_TABLE,

		Kind: EdgeKind::Enum::Guards,
	},
	EdgeFields {
		From: NAME_GATE,

		To: NAME_CONTRACT,

		Kind: EdgeKind::Enum::Guards,
	},
];

/// Builds one canonical node row from its typed body.
pub fn Node_Row(Fields: &NodeFields) -> NodeRow {
	NodeRow::From_Body(format!("WiringNode:{}", Fields.ID), *Fields)
}

/// Builds one canonical edge row from its typed body and position.
pub fn Edge_Row(Position: usize, Fields: &EdgeFields) -> EdgeRow {
	EdgeRow::From_Body(
		format!("WiringEdge:{:02}:{}:{}", Position + 1, Fields.From, Fields.To),
		*Fields,
	)
}

/// Every canonical wiring node row, in declaration order.
pub fn Nodes() -> Vec<NodeRow> { NODES.iter().map(Node_Row).collect() }

/// Every canonical wiring edge row, in declaration order.
pub fn Edges() -> Vec<EdgeRow> {
	EDGES
		.iter()
		.enumerate()
		.map(|(Position, Fields)| Edge_Row(Position, Fields))
		.collect()
}

/// The canonical node row named `Name`, when declared.
pub fn Node_Of(Name: &str) -> Option<NodeRow> {
	NODES.iter().find(|Fields| Fields.Name == Name).map(Node_Row)
}

/// Projects one canonical node row to the shared Compositional graph node
/// vocabulary.
pub fn Vocabulary_Node(
	Row: &NodeRow,
) -> Compositional::Graph::Vocabulary::Node::Struct {
	let Kind = match Row.Body.Kind {
		NodeKind::Enum::Invocation => "invocation",

		NodeKind::Enum::Operation => "operation",

		NodeKind::Enum::Binding => "binding",

		NodeKind::Enum::Capability => "capability",

		NodeKind::Enum::Guard => "guard",
	};

	Compositional::Graph::Vocabulary::Node::From_Kind::Fn(Kind, Row.Body.Name)
		.expect("wiring node kind")
}

/// Projects every canonical node row to the shared Compositional graph
/// vocabulary.
pub fn Vocabulary_Nodes() -> Vec<Compositional::Graph::Vocabulary::Node::Struct>
{
	Nodes().iter().map(Vocabulary_Node).collect()
}

/// Projects one canonical edge row to the shared Compositional graph connection
/// row.
pub fn Vocabulary_Connection(
	Row: &EdgeRow,
) -> Option<Compositional::Graph::Structure::Connection::Struct> {
	use Compositional::Graph::Vocabulary::Edge::VocabularyEdge as Edge;

	let From = Node_Of(Row.Body.From)?;

	let To = Node_Of(Row.Body.To)?;

	let Kind = match Row.Body.Kind {
		EdgeKind::Enum::Uses => Edge::Uses,

		EdgeKind::Enum::Binds => Edge::Binds,

		EdgeKind::Enum::Requires => Edge::Requires,

		EdgeKind::Enum::Guards => Edge::Guards,
	};

	Some(Compositional::Graph::Structure::Connection::New::Fn(
		Vocabulary_Node(&From),
		Kind,
		Vocabulary_Node(&To),
	))
}

/// Projects every canonical edge row to the shared Compositional graph
/// vocabulary.
pub fn Vocabulary_Connections()
-> Vec<Compositional::Graph::Structure::Connection::Struct> {
	Edges().iter().filter_map(Vocabulary_Connection).collect()
}

/// Renders the Atlas node declaration (`AtlasNodes::NODES`) from the canonical
/// rows.
pub fn Atlas_Text() -> String {
	let mut Out = String::from(
		"Mountain.Wiring|Wiring|Land/Element/Mountain/Configuration/Source/Wiring.rs|nodes=Land/Element/Mountain/Configuration/Source/AtlasNodes.rs,owner=Mountain,version=0.1\n",
	);

	for Row in Nodes() {
		Out.push_str(&format!(
			"Mountain.Wiring.Node.{}|GraphNode|Mountain.Wiring|GraphKind={},Name={}\n",
			Row.Body.ID,
			Row.Body.Kind.Label(),
			Row.Body.Name,
		));
	}

	for (Position, Row) in Edges().iter().enumerate() {
		Out.push_str(&format!(
			"Mountain.Wiring.Edge.{:02}|GraphEdge|Mountain.Wiring|From={},Kind={},To={}\n",

			Position + 1,

			Row.Body.From,

			Row.Body.Kind.As_Str(),

			Row.Body.To,
		));
	}

	Out
}
