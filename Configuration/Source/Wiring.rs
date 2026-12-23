//! # LibraryMountain::Wiring: the Mountain-local `$executeCommand` wiring graph
//!
//! ## Contract
//!
//! - Declares the `$executeCommand` call chain as a `Compositional::Graph`
//!   `Connective`: the `ExtHostRPC/MainThreadCommandsShape/$executeCommand`
//!   tile (`Invocation`), `RPC::Family::Resolve` and
//!   `RPC::Dispatch::Resolve_Method` (`Operation`), the generated
//!   `Generated::RPC` tables `GAPS`/`HANDLERS`/`METHODS`/`DISPATCH`
//!   (`Binding`), the generated `Generated::Index::Contract::Surface`
//!   (`Capability`) and the `Water_Generated` feature gate (`Guard`).
//! - `Nodes()` and `Connections()` return the declared rows; `Graph()` folds
//!   them through `Connective::Fold` (dedup, sorted, acyclic, digest) and
//!   validates every endpoint.
//! - `Impact(Graph, Node)` returns the node and every node that transitively
//!   depends on it, sorted by canonical key; a `Guards` edge makes the guarded
//!   node depend on the guard, every other edge makes the source depend on the
//!   destination, and an absent node has no impact.
//! - Edge kinds: the tile `Uses` the family, the family `Uses` dispatch,
//!   dispatch `Requires` every generated table, the tile `Binds` the generated
//!   `Surface` contract, and the `Water_Generated` guard `Guards` the tile,
//!   both operations, every table and the contract.
//! - `MUST` stay a declaration over existing `Compositional::Graph` types; it
//!   changes no runtime dispatch behavior.
//!
//! ## Limits
//!
//! - Prototype only: the graph is a checked-in declaration, not an interpreter,
//!   and no runtime code reads it.
//! - Node names use `.` separators because `Node::Check` refuses `:` and `|`.
//! - Compiled only with `Water_Generated`, the gate of the chain it declares.

use Compositional::Graph::{Connection, Connective, Edge, Node};

/// Tile id of the `$executeCommand` tile.
pub const TILE:&str =
	crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::TILE;

/// Matched VS Code surface of the `$executeCommand` tile.
pub const SURFACE:&str =
	crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::SURFACE;

/// Shape segment of the `$executeCommand` tile.
pub const SHAPE:&str =
	crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::SHAPE;

/// Method segment of the `$executeCommand` tile.
pub const METHOD:&str =
	crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::METHOD;

/// Node name of the RPC family resolver.
pub const FAMILY:&str = "Mountain.RPC.Family.Resolve";

/// Node name of the RPC method dispatcher.
pub const DISPATCH:&str = "Mountain.RPC.Dispatch.Resolve_Method";

/// Node name of the generated gap table.
pub const GAPS:&str = "Generated.RPC.GAPS";

/// Node name of the generated handler table.
pub const HANDLERS:&str = "Generated.RPC.HANDLERS";

/// Node name of the generated method table.
pub const METHODS:&str = "Generated.RPC.METHODS";

/// Node name of the generated dispatch table.
pub const DISPATCH_TABLE:&str = "Generated.RPC.DISPATCH";

/// Node name of the generated surface contract.
pub const CONTRACT:&str = "Generated.Index.Contract.Surface";

/// Node name of the feature gate guarding the chain.
pub const GATE:&str = "Water_Generated";

/// The tile invocation node.
pub fn Tile() -> Node { Node::Invocation(TILE.to_string()) }

/// The RPC family resolver node.
pub fn Family() -> Node { Node::Operation(FAMILY.to_string()) }

/// The RPC method dispatcher node.
pub fn Dispatcher() -> Node { Node::Operation(DISPATCH.to_string()) }

/// The generated gap table node.
pub fn Gap_Table() -> Node { Node::Binding(GAPS.to_string()) }

/// The generated handler table node.
pub fn Handler_Table() -> Node { Node::Binding(HANDLERS.to_string()) }

/// The generated method table node.
pub fn Method_Table() -> Node { Node::Binding(METHODS.to_string()) }

/// The generated dispatch table node.
pub fn Dispatch_Table() -> Node { Node::Binding(DISPATCH_TABLE.to_string()) }

/// The generated surface contract node.
pub fn Contract() -> Node { Node::Capability(CONTRACT.to_string()) }

/// The `Water_Generated` feature gate node.
pub fn Gate() -> Node { Node::Guard(GATE.to_string()) }

/// Every node declared by the `$executeCommand` wiring graph.
pub fn Nodes() -> Vec<Node> {
	vec![
		Tile(),
		Family(),
		Dispatcher(),
		Gap_Table(),
		Handler_Table(),
		Method_Table(),
		Dispatch_Table(),
		Contract(),
		Gate(),
	]
}

/// Every typed edge declared by the `$executeCommand` wiring graph.
pub fn Connections() -> Vec<Connection> {
	let mut Out = vec![
		Connection::New(Tile(), Edge::Uses, Family()),
		Connection::New(Family(), Edge::Uses, Dispatcher()),
		Connection::New(Tile(), Edge::Binds, Contract()),
	];

	for Table in
		[Gap_Table(), Handler_Table(), Method_Table(), Dispatch_Table()]
	{
		Out.push(Connection::New(Dispatcher(), Edge::Requires, Table));
	}

	for Guarded in [
		Tile(),
		Family(),
		Dispatcher(),
		Gap_Table(),
		Handler_Table(),
		Method_Table(),
		Dispatch_Table(),
		Contract(),
	] {
		Out.push(Connection::New(Gate(), Edge::Guards, Guarded));
	}

	Out
}

/// Fold and validate the `$executeCommand` wiring graph.
///
/// # Errors
///
/// Returns the fold failure text when a node is unnamed, an edge has a
/// dangling endpoint, or the graph contains a cycle, and the validation error
/// when a folded endpoint is missing.
pub fn Graph() -> Result<Connective, String> {
	let Folded =
		Connective::Fold(Nodes(), Connections()).map_err(|Why| Why.Text())?;

	Folded.Validate()?;

	Ok(Folded)
}

/// The node and every node that transitively depends on it, sorted by
/// canonical key.
///
/// A `Guards` edge makes the guarded node depend on the guard; every other
/// edge makes the source depend on the destination.
///
/// A node not present in `Graph` has an empty impact.
pub fn Impact(Graph:&Connective, Target:&Node) -> Vec<Node> {
	let mut Seen = Vec::new();

	if !Graph.Has(Target) {
		return Seen;
	}

	Seen.push(Target.clone());

	let mut Index = 0;

	while Index < Seen.len() {
		let Current = Seen[Index].clone();

		Index += 1;

		for Each in &Graph.Connections {
			let (Dependent, Dependency) = if Each.Edge == Edge::Guards {
				(&Each.To, &Each.From)
			} else {
				(&Each.From, &Each.To)
			};

			if Dependency != &Current {
				continue;
			}

			if !Seen.iter().any(|Known| Known == Dependent) {
				Seen.push(Dependent.clone());
			}
		}
	}

	Seen.sort_by_key(Node::Key);

	Seen.dedup();

	Seen
}
