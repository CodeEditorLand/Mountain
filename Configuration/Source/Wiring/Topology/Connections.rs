//! # LibraryMountain::Wiring::Topology::Connections: every wiring graph edge

/// Every typed edge declared by the `$executeCommand` wiring graph.
pub fn Fn() -> Vec<Connection> {

	let mut Out = vec![
		Connection::New(Tile::Fn(), Edge::Uses, Family::Fn()),

		Connection::New(Family::Fn(), Edge::Uses, Dispatcher::Fn()),

		Connection::New(Tile::Fn(), Edge::Binds, Contract::Fn()),
	];

	for Table in [
		Gap_Table::Fn(),

		Handler_Table::Fn(),

		Method_Table::Fn(),

		Dispatch_Table::Fn(),
	] {
		Out.push(Connection::New(Dispatcher::Fn(), Edge::Requires, Table));
	}

	for Guarded in [
		Tile::Fn(),

		Family::Fn(),

		Dispatcher::Fn(),

		Gap_Table::Fn(),

		Handler_Table::Fn(),

		Method_Table::Fn(),

		Dispatch_Table::Fn(),

		Contract::Fn(),
	] {
		Out.push(Connection::New(Gate::Fn(), Edge::Guards, Guarded));
	}

	use crate::Wiring::Node::{
		Contract,
		Dispatch_Table,
		Dispatcher,
		Family,
		Gap_Table,
		Gate,
		Handler_Table,
		Method_Table,
		Tile,
	};

	Out
}

use Compositional::Graph::{
	Structure::Connection::Struct as Connection,
	Vocabulary::Edge::Enum as Edge,
};
