//! # LibraryMountain::Command::Registry::Projection: Container rows for the generated command catalogue
//!
//! ## Contract
//!
//! - `Rows()` projects every generated `Store::Command` catalogue row (`ALL`) into one
//!   canonical `Notice<CommandKind>` Container row (`Common::Notice::Command`) with a typed
//!   descriptor body: ID `Command:<ID>`, Kind `Contribution`, Pattern `Command`, Shape
//!   `Command`, Member `<ID>`, TypeSignature `<Title>`, Source `Store::Command`.
//! - `Contribution_Rows()` projects the folded contribution gateway rows
//!   (`CONTRIBUTION_COMMANDS`) into the same Container rows, filling the Handle (handler key),
//!   Key (argument contract), Capability, Provider (Native/Relay) and RowState slots from the
//!   gateway row.
//! - `Graph()` returns one `ContainerGraph` over both row sets plus one `Provides` Link per
//!   contribution command from the command row to its handler key.
//! - The projection derives only from the generated tables; no hand table is authored here.
//!
//! ## Limits
//!
//! - Pure projection: the generated tables remain the single source of truth; an absent store
//!   yields empty rows.

/// One canonical `Notice<CommandKind>` Container row per generated command catalogue row.
pub fn Rows() -> Vec<Common::Notice::Command> {
	super::ALL.iter().map(|(ID, Title)| Row(ID, Title)).collect()
}

/// Builds the canonical `Notice<CommandKind>` row for one catalogue command.
pub fn Row(ID:&str, Title:&str) -> Common::Notice::Command {
	let Address = format!("Command:{ID}");

	let Body = Common::Surface::Descriptor::Struct {
		ID: Address.clone(),

		Kind: Common::Surface::Kind::Enum::Contribution,

		Pattern: Common::Surface::Pattern::Enum::Command,

		Shape: String::from("Command"),

		Member: ID.to_string(),

		TypeSignature: Title.to_string(),

		Direction: String::from("Local"),

		Request: String::new(),

		Response: String::new(),

		Event: String::new(),

		Stream: String::new(),

		Handle: String::new(),

		Key: String::new(),

		Codec: String::from("None"),

		Owner: String::from("Mountain"),

		ReplyPolicy: String::from("None"),

		EffectPolicy: String::from("None"),

		Guard: String::from("None"),

		SessionScope: String::from("Stateless"),

		Capability: String::new(),

		Tier: String::from("Mountain"),

		Provenance: String::from("Rest.Fact.Store.Command@1"),

		Certificate: String::new(),

		Tests: String::new(),

		Family: String::from("Command"),

		Source: String::from("Store::Command"),

		State: Common::Notice::NoticeStatus::Enum::Implemented,

		Implementation: Common::Surface::State::Implementation::Enum::Native,

		Verification: Common::Surface::State::Verification::Enum::Static,

		Weight: 1,

		Tile: String::new(),

		Match: String::new(),

		Provider: String::from("Native"),

		RowState: String::from("Descriptor"),
	};

	Common::Notice::Command::From_Body(Address, Body)
}

/// One canonical `Notice<CommandKind>` Container row per contribution gateway command.
pub fn Contribution_Rows() -> Vec<Common::Notice::Command> {
	super::CONTRIBUTION_COMMANDS
		.iter()
		.map(|Each| {
			let mut Row = Row(Each.ID, Each.ID);

			Row.Body.Handle = Each.Handler_Key.to_string();

			Row.Body.Key = Each.Arguments.to_string();

			Row.Body.Capability = Each.Capability.to_string();

			Row.Body.Provider = match Each.Routed {
				true => String::from("Native"),

				false => String::from("Relay"),
			};

			Row.Body.RowState = Each.State.to_string();

			Row
		})
		.collect()
}

/// One ContainerGraph over the command catalogue, contribution rows and their routing links.
pub fn Graph() -> Common::Notice::ContainerGraph {
	let mut Graph = Common::Notice::ContainerGraph::New();

	for Each in Rows() {
		Graph.Containers.push(Common::Notice::ContainerRef::Resolved(
			Each.NoticeID.clone(),
			String::from("Command"),
		));
	}

	for Each in Contribution_Rows() {
		if !Graph
			.Containers
			.iter()
			.any(|Container| Container.EntityID() == Some(Each.NoticeID.as_str()))
		{
			Graph.Containers.push(Common::Notice::ContainerRef::Resolved(
				Each.NoticeID.clone(),
				String::from("Command"),
			));
		}

		if !Each.Body.Handle.is_empty() {
			Graph.Links.push(
				Common::Notice::Link::<Common::Notice::Provides>::New(
					Each.NoticeID.clone(),
					Each.Body.Handle.clone(),
					String::from("Contribution"),
				)
				.Body,
			);
		}
	}

	Graph
}
