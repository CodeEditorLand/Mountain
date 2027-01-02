//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::ReplayShard: typed replay shard reactor
//!
//! One shard of the opt-in `ReactorTerminal` replay store. A shard owns the
//! bounded `ByteRing` buffers and the `started` handoff flag for the terminal
//! ids routed to it, and is driven by a `Reactor` actor task. Every append,
//! start, snapshot and removal is a typed command on the same FIFO mailbox, so
//! the append-versus-`localPty:start` decision is made atomically inside one
//! shard command instead of under a shared map lock.

/// Per-terminal replay state owned by a shard.
pub(crate) struct TerminalReplay {
	/// Newest `MaxBufferedBytes` bytes retained for replay.
	pub(crate) ring: ByteRing,

	/// Whether `localPty:start` has handed the terminal over to live output.
	pub(crate) started: bool,
}

/// Commands accepted by a replay shard.
pub(crate) enum ReplayCommand {
	/// Register a terminal with its initial started flag (from the terminal
	/// state created before the PTY reader task is spawned).
	Register { terminal: u64, started: bool },

	/// Append bytes and reply whether the terminal is already started (so the
	/// caller should emit the chunk live). Unregistered terminals default to
	/// `started = false` and buffer.
	Append { terminal: u64, bytes: Vec<u8>, reply: oneshot::Sender<bool> },

	/// Atomically mark a terminal started and reply its replay bytes only when
	/// it was not already started.
	Start { terminal: u64, reply: oneshot::Sender<Vec<u8>> },

	/// Empty a terminal's ring while preserving its started flag
	/// (clear-buffer). No-op when the terminal is unregistered.
	Clear { terminal: u64 },

	/// Drop a terminal's whole replay state (process exit), so a reused id
	/// starts fresh.
	Forget { terminal: u64 },

	/// Reply with the terminal's current replay bytes, oldest first.
	Snapshot { terminal: u64, reply: oneshot::Sender<Vec<u8>> },

	/// Reply with every terminal owned by this shard, ordered by terminal id.
	ReplayAll { reply: oneshot::Sender<Vec<(u64, Vec<u8>)>> },
}

/// Events emitted by a replay shard. The shard has no observers yet; the
/// actor runner still gets a no-op sink so this enum stays uninhabited.
pub(crate) enum ReplayEvent {}

/// Owns the replay state for one shard of terminal ids.
pub(crate) struct ReplayShard {
	capacity: usize,

	terminals: BBTreeMap<u64, TerminalReplay>,
}

impl ReplayShard {
	/// Creates an empty shard whose rings keep at most `capacity` bytes each.
	pub(crate) fn new(capacity: usize) -> Self {
		Self { capacity, terminals: BBTreeMap::new() }
	}

	fn terminal_or_insert(
		&mut self,

		terminal: u64,

		started: bool,
	) -> &mut TerminalReplay {
		let capacity = self.capacity;

		self.terminals.entry(terminal).or_insert_with(|| {
			TerminalReplay { ring: ByteRing::new(capacity), started }
		})
	}

	/// Applies one command. Kept separate from `handle` so the shard logic can
	/// be unit-tested without a Tokio runtime or actor runner.
	pub(crate) fn apply(&mut self, command: ReplayCommand) {
		match command {
			ReplayCommand::Register { terminal, started } => {
				self.terminal_or_insert(terminal, started).started = started;
			},

			ReplayCommand::Append { terminal, bytes, reply } => {
				let Replay = self.terminal_or_insert(terminal, false);

				Replay.ring.push_slice(&bytes);

				let _ = reply.send(Replay.started);
			},

			ReplayCommand::Start { terminal, reply } => {
				let Replay = self.terminal_or_insert(terminal, false);

				let _ = reply.send(if Replay.started {
					Vec::new()
				} else {
					Replay.started = true;

					Replay.ring.to_vec()
				});
			},

			ReplayCommand::Clear { terminal } => {
				if let Some(Replay) = self.terminals.get_mut(&terminal) {
					Replay.ring.clear();
				}
			},

			ReplayCommand::Forget { terminal } => {
				self.terminals.remove(&terminal);
			},

			ReplayCommand::Snapshot { terminal, reply } => {
				let _ = reply.send(
					self.terminals
						.get(&terminal)
						.map(|Replay| Replay.ring.to_vec())
						.unwrap_or_default(),
				);
			},

			ReplayCommand::ReplayAll { reply } => {
				let mut All: Vec<(u64, Vec<u8>)> = self
					.terminals
					.iter()
					.map(|(&terminal, Replay)| (terminal, Replay.ring.to_vec()))
					.filter(|(_, Bytes)| !Bytes.is_empty())
					.collect();

				All.sort_by_key(|(terminal, _)| *terminal);

				let _ = reply.send(All);
			},
		}
	}
}

impl ReactorActor for ReplayShard {
	type Command = ReplayCommand;

	type Event = ReplayEvent;

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		self.apply(command);
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn RegisterOf(Shard: &mut ReplayShard, Terminal: u64, Started: bool) {
		Shard.apply(ReplayCommand::Register {
			terminal: Terminal,
			started: Started,
		});
	}

	fn AppendOf(Shard: &mut ReplayShard, Terminal: u64, Bytes: &[u8]) -> bool {
		let (Reply, mut Response) = oneshot::channel();

		Shard.apply(ReplayCommand::Append {
			terminal: Terminal,
			bytes: Bytes.to_vec(),
			reply: Reply,
		});

		Response.try_recv().unwrap_or(false)
	}

	fn StartOf(Shard: &mut ReplayShard, Terminal: u64) -> Vec<u8> {
		let (Reply, mut Response) = oneshot::channel();

		Shard.apply(ReplayCommand::Start { terminal: Terminal, reply: Reply });

		Response.try_recv().unwrap_or_default()
	}

	fn SnapshotOf(Shard: &mut ReplayShard, Terminal: u64) -> Vec<u8> {
		let (Reply, mut Response) = oneshot::channel();

		Shard.apply(ReplayCommand::Snapshot {
			terminal: Terminal,
			reply: Reply,
		});

		Response.try_recv().unwrap_or_default()
	}

	fn ReplayOf(Shard: &mut ReplayShard) -> Vec<(u64, Vec<u8>)> {
		let (Reply, mut Response) = oneshot::channel();

		Shard.apply(ReplayCommand::ReplayAll { reply: Reply });

		Response.try_recv().unwrap_or_default()
	}

	#[test]
	fn Append_Keeps_Newest_Bytes_Oldest_First() {
		let mut Shard = ReplayShard::new(8);

		assert!(!AppendOf(&mut Shard, 1, b"abc"));

		assert!(!AppendOf(&mut Shard, 1, b"def"));

		assert_eq!(SnapshotOf(&mut Shard, 1), b"abcdef".to_vec());

		assert!(!AppendOf(&mut Shard, 1, b"ghijkl"));

		// 12 bytes appended into an 8-byte ring: the oldest 4 bytes drop and
		// the remaining suffix replays oldest-to-newest.
		assert_eq!(SnapshotOf(&mut Shard, 1), b"efghijkl".to_vec());
	}

	#[test]
	fn Append_Before_Start_Replays_Once_And_Does_Not_Emit_Live() {
		let mut Shard = ReplayShard::new(16);

		assert!(!AppendOf(&mut Shard, 1, b"one"));

		assert!(!AppendOf(&mut Shard, 1, b"two"));

		assert_eq!(StartOf(&mut Shard, 1), b"onetwo".to_vec());

		// A second start must not replay the same bytes again.
		assert!(StartOf(&mut Shard, 1).is_empty());

		// The ring is retained for snapshot/replay-events, like the default
		// map.
		assert_eq!(SnapshotOf(&mut Shard, 1), b"onetwo".to_vec());
	}

	#[test]
	fn Start_Before_Append_Emits_Live_Once_And_Replay_Is_Empty() {
		let mut Shard = ReplayShard::new(16);

		assert!(StartOf(&mut Shard, 1).is_empty());

		assert!(AppendOf(&mut Shard, 1, b"late"));

		assert!(StartOf(&mut Shard, 1).is_empty());

		assert_eq!(SnapshotOf(&mut Shard, 1), b"late".to_vec());
	}

	#[test]
	fn Register_Honours_Initial_Started_Flag() {
		let mut Shard = ReplayShard::new(16);

		RegisterOf(&mut Shard, 1, false);

		assert!(!AppendOf(&mut Shard, 1, b"buffered"));

		RegisterOf(&mut Shard, 2, true);

		assert!(AppendOf(&mut Shard, 2, b"live"));

		assert_eq!(StartOf(&mut Shard, 1), b"buffered".to_vec());

		assert!(StartOf(&mut Shard, 2).is_empty());

		assert_eq!(SnapshotOf(&mut Shard, 2), b"live".to_vec());
	}

	#[test]
	fn Clear_Empties_Ring_But_Keeps_Started_For_Live_Output() {
		let mut Shard = ReplayShard::new(16);

		assert!(StartOf(&mut Shard, 1).is_empty());

		assert!(AppendOf(&mut Shard, 1, b"before"));

		Shard.apply(ReplayCommand::Clear { terminal: 1 });

		assert!(SnapshotOf(&mut Shard, 1).is_empty());

		assert!(ReplayOf(&mut Shard).is_empty());

		// Default clearBuffer only drops replay bytes; the terminal state's
		// PTYStarted stays true, so later output is emitted live.
		assert!(AppendOf(&mut Shard, 1, b"after"));

		assert_eq!(SnapshotOf(&mut Shard, 1), b"after".to_vec());

		assert!(StartOf(&mut Shard, 1).is_empty());
	}

	#[test]
	fn Clear_Before_Start_Replays_Only_Post_Clear_Bytes() {
		let mut Shard = ReplayShard::new(16);

		assert!(!AppendOf(&mut Shard, 1, b"one"));

		Shard.apply(ReplayCommand::Clear { terminal: 1 });

		assert!(!AppendOf(&mut Shard, 1, b"two"));

		assert_eq!(StartOf(&mut Shard, 1), b"two".to_vec());
	}

	#[test]
	fn Clear_Unknown_Terminal_Is_A_Noop() {
		let mut Shard = ReplayShard::new(16);

		Shard.apply(ReplayCommand::Clear { terminal: 99 });

		assert!(SnapshotOf(&mut Shard, 99).is_empty());

		// Still unregistered, so an append defaults to buffering.
		assert!(!AppendOf(&mut Shard, 99, b"late"));

		assert_eq!(StartOf(&mut Shard, 99), b"late".to_vec());
	}

	#[test]
	fn Forget_Drops_Entry_And_Started_Flag_For_Exit() {
		let mut Shard = ReplayShard::new(16);

		assert!(StartOf(&mut Shard, 1).is_empty());

		assert!(AppendOf(&mut Shard, 1, b"live"));

		assert!(!AppendOf(&mut Shard, 2, b"two"));

		Shard.apply(ReplayCommand::Forget { terminal: 1 });

		assert!(SnapshotOf(&mut Shard, 1).is_empty());

		assert_eq!(SnapshotOf(&mut Shard, 2), b"two".to_vec());

		assert_eq!(ReplayOf(&mut Shard), vec![(2, b"two".to_vec())]);

		// A forgotten id starts fresh: an unregistered append buffers again.
		assert!(!AppendOf(&mut Shard, 1, b"again"));

		assert_eq!(StartOf(&mut Shard, 1), b"again".to_vec());
	}

	#[test]
	fn ReplayAll_Orders_By_Terminal_ID() {
		let mut Shard = ReplayShard::new(16);

		for (Terminal, Bytes) in
			[(7u64, &b"seven"[..]), (2, &b"two"[..]), (5, &b"five"[..])]
		{
			assert!(!AppendOf(&mut Shard, Terminal, Bytes));
		}

		let All = ReplayOf(&mut Shard);

		assert_eq!(
			All.iter().map(|(terminal, _)| *terminal).collect::<Vec<_>>(),
			vec![2, 5, 7]
		);

		assert_eq!(All[0].1, b"two".to_vec());
	}

	#[test]
	fn Snapshot_Of_Unknown_Terminal_Is_Empty() {
		let mut Shard = ReplayShard::new(16);

		assert!(SnapshotOf(&mut Shard, 99).is_empty());

		assert!(ReplayOf(&mut Shard).is_empty());
	}

	#[test]
	fn Append_And_Start_Race_Delivers_Each_Chunk_Exactly_Once() {
		let Chunks: [&[u8]; 4] = [b"a", b"b", b"c", b"d"];

		// Appends first, then Start: every chunk is replayed, none live.
		let mut Shard = ReplayShard::new(64);

		let mut Live = Vec::new();

		for Chunk in Chunks {
			if AppendOf(&mut Shard, 1, Chunk) {
				Live.extend_from_slice(Chunk);
			}
		}

		let mut Delivered = StartOf(&mut Shard, 1);

		Delivered.extend_from_slice(&Live);

		assert_eq!(Delivered, b"abcd".to_vec());

		// Start first, then appends: every chunk is live, replay is empty.
		let mut Shard = ReplayShard::new(64);

		let mut Live = Vec::new();

		let mut Delivered = StartOf(&mut Shard, 1);

		for Chunk in Chunks {
			if AppendOf(&mut Shard, 1, Chunk) {
				Live.extend_from_slice(Chunk);
			}
		}

		Delivered.extend_from_slice(&Live);

		assert_eq!(Delivered, b"abcd".to_vec());

		// Mixed: a,b buffer and replay; Start; c,d emit live.
		let mut Shard = ReplayShard::new(64);

		let mut Live = Vec::new();

		for &Chunk in &Chunks[..2] {
			if AppendOf(&mut Shard, 1, Chunk) {
				Live.extend_from_slice(Chunk);
			}
		}

		let mut Delivered = StartOf(&mut Shard, 1);

		for &Chunk in &Chunks[2..] {
			if AppendOf(&mut Shard, 1, Chunk) {
				Live.extend_from_slice(Chunk);
			}
		}

		Delivered.extend_from_slice(&Live);

		assert_eq!(Delivered, b"abcd".to_vec());
	}
}

use bbtree::unsync::BBTreeMap;
use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor as ReactorActor;
use ::Reactor::ByteRing::ByteRing;
use tokio::sync::oneshot;
