//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::ReplayRouter: sharded replay router (ReactorTerminal)
//!
//! Lazily spawns N `ReplayShard` reactors (1..=8, sized from available
//! parallelism) and routes terminal ids to a shard by `TerminalID % shards`.
//! The `OnceLock` holds only `ReactorHandle`s, so senders never take a shared
//! replay map lock; each shard serialises its own commands through its typed
//! mailbox and owns the atomic append/start handoff for its terminals.

/// Bounded mailbox capacity per shard. Commands are small and the shard does
/// no I/O, so a full queue means producers are far ahead of the reactor.
const MailboxCapacity: usize = 1024;

type ShardHandle = ReactorHandle<ReplayCommand>;

struct ReplayRouter {
	shards: Vec<ShardHandle>,
}

impl ReplayRouter {
	fn new(shards: Vec<ShardHandle>) -> Self { Self { shards } }

	fn shard_of(&self, TerminalID: u64) -> &ShardHandle {
		&self.shards[ShardIndex(TerminalID, self.shards.len())]
	}
}

/// Number of replay shards: available parallelism, clamped to `1..=8`.
fn ShardCount() -> usize {
	std::thread::available_parallelism()
		.map(|Count| Count.get())
		.unwrap_or(4)
		.clamp(1, 8)
}

/// Stable routing from a terminal id to a shard index. Modulo (rather than a
/// randomised hasher) keeps a terminal pinned to the same shard for its life.
pub(crate) fn ShardIndex(TerminalID: u64, ShardCount: usize) -> usize {
	(TerminalID % ShardCount.max(1) as u64) as usize
}

static Router: OnceLock<ReplayRouter> = OnceLock::new();

/// Returns the lazily spawned shard handles. Must be called from async
/// functions running under a Tokio runtime, because `spawn` uses
/// `tokio::spawn`.
fn ActiveRouter() -> &'static ReplayRouter {
	Router.get_or_init(|| {
		let Count = ShardCount();

		ReplayRouter::new(
			(0..Count)
				.map(|_| {
					let (Handle, _Runner) = spawn(
						ReplayShard::new(MaxBufferedBytes),
						MailboxCapacity,
						|_Event: ReplayEvent| {},
					);

					Handle
				})
				.collect(),
		)
	})
}

/// Registers a terminal's initial started flag on its shard. Called after the
/// terminal state is registered and before the PTY reader task can append.
pub(crate) async fn Register(TerminalID: u64, Started: bool) {
	let _ = ActiveRouter()
		.shard_of(TerminalID)
		.send(ReplayCommand::Register {
			terminal: TerminalID,
			started: Started,
		})
		.await;
}

/// Enqueues an append and awaits the shard's started bit: `true` means the
/// terminal was already started, so the caller should emit the chunk live;
/// `false` means the bytes were buffered for `Start` to replay. The shard
/// stores the bytes and reads the flag in one command, making the
/// append-versus-start decision atomic. On a closed shard, fail open to live
/// emit rather than dropping the chunk.
pub(crate) async fn Append(TerminalID: u64, Bytes: &[u8]) -> bool {
	let (Reply, Response) = oneshot::channel();

	if ActiveRouter()
		.shard_of(TerminalID)
		.send(ReplayCommand::Append {
			terminal: TerminalID,
			bytes: Bytes.to_vec(),
			reply: Reply,
		})
		.await
		.is_err()
	{
		return true;
	}

	Response.await.unwrap_or(true)
}

/// Atomically marks the terminal started and returns the buffered replay bytes
/// only if this call performed the transition; an already-started terminal
/// yields an empty replay. Appends after this return `true` from `Append` and
/// are emitted live.
pub(crate) async fn Start(TerminalID: u64) -> Vec<u8> {
	let (Reply, Response) = oneshot::channel();

	if ActiveRouter()
		.shard_of(TerminalID)
		.send(ReplayCommand::Start { terminal: TerminalID, reply: Reply })
		.await
		.is_err()
	{
		return Vec::new();
	}

	Response.await.unwrap_or_default()
}

/// Clears the terminal's ring on its shard while preserving its `started`
/// flag. Default `clearBuffer` only drops replay bytes; the terminal state's
/// `PTYStarted` stays true, so later output must still emit live. No-op when
/// the terminal is unregistered. FIFO mailbox order means a later snapshot
/// cannot observe the cleared bytes.
pub(crate) async fn Clear(TerminalID: u64) {
	let _ = ActiveRouter()
		.shard_of(TerminalID)
		.send(ReplayCommand::Clear { terminal: TerminalID })
		.await;
}

/// Drops the terminal's whole replay entry (ring and started flag) on process
/// exit, so a reused id would start fresh.
pub(crate) async fn Forget(TerminalID: u64) {
	let _ = ActiveRouter()
		.shard_of(TerminalID)
		.send(ReplayCommand::Forget { terminal: TerminalID })
		.await;
}

/// Asks the terminal's shard for its current replay bytes (oldest first).
pub(crate) async fn Snapshot(TerminalID: u64) -> Vec<u8> {
	let (Reply, Response) = oneshot::channel();

	if ActiveRouter()
		.shard_of(TerminalID)
		.send(ReplayCommand::Snapshot { terminal: TerminalID, reply: Reply })
		.await
		.is_err()
	{
		return Vec::new();
	}

	Response.await.unwrap_or_default()
}

/// Asks every shard for its terminal buffers and merges them in terminal-id
/// order, matching the default `BBTreeMap` replay order.
pub(crate) async fn ReplayAll() -> Vec<(u64, Vec<u8>)> {
	let Active = ActiveRouter();

	let mut Responses = Vec::with_capacity(Active.shards.len());

	for Shard in &Active.shards {
		let (Reply, Response) = oneshot::channel();

		if Shard.send(ReplayCommand::ReplayAll { reply: Reply }).await.is_ok() {
			Responses.push(Response);
		}
	}

	let mut All: Vec<(u64, Vec<u8>)> = Vec::new();

	for Response in Responses {
		if let Ok(mut Entries) = Response.await {
			All.append(&mut Entries);
		}
	}

	All.sort_by_key(|(Terminal, _)| *Terminal);

	All
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Shard_Index_Is_Stable_And_In_Range() {
		for Terminal in 0..64u64 {
			let Index = ShardIndex(Terminal, 4);

			assert!(Index < 4);

			assert_eq!(Index, ShardIndex(Terminal, 4));

			assert_eq!(Index, (Terminal % 4) as usize);
		}

		assert_eq!(ShardIndex(5, 1), 0);
	}

	#[test]
	fn Adjacent_Terminals_Spread_Across_Shards() {
		let Indices: Vec<usize> =
			(1..=8).map(|Terminal| ShardIndex(Terminal, 8)).collect();

		assert_eq!(
			Indices,
			(1..=8).map(|Terminal| (Terminal % 8) as usize).collect::<Vec<_>>()
		);
	}

	#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
	async fn Router_Appends_Starts_Removes_Replays_And_Races_Atomically() {
		let First = 0xABCD_0001u64;

		let Second = 0xABCD_0002u64;

		let Third = 0xABCD_0003u64;

		let Fourth = 0xABCD_0004u64;

		// Unregistered terminal: appends buffer and Start replays once.
		assert!(!Append(First, b"hello ").await);

		assert!(!Append(First, b"world").await);

		assert_eq!(Snapshot(First).await, b"hello world".to_vec());

		assert_eq!(Start(First).await, b"hello world".to_vec());

		assert!(Start(First).await.is_empty());

		assert!(Append(First, b"!").await);

		// Registered with started=false: buffers until Start.
		Register(Second, false).await;

		assert!(!Append(Second, b"other").await);

		// Clear before Start drops the buffered bytes but keeps it unstarted.
		Clear(Second).await;

		assert!(Snapshot(Second).await.is_empty());

		assert!(!Append(Second, b"other").await);

		assert_eq!(Start(Second).await, b"other".to_vec());

		// Registered with started=true: appends emit live, Start replays
		// nothing.
		Register(Third, true).await;

		assert!(Append(Third, b"live").await);

		assert!(Start(Third).await.is_empty());

		let All = ReplayAll().await;

		assert!(All.contains(&(First, b"hello world!".to_vec())));

		assert!(All.contains(&(Second, b"other".to_vec())));

		assert!(All.contains(&(Third, b"live".to_vec())));

		// Clear preserves started: next append is live, not buffered.
		Clear(First).await;

		assert!(Snapshot(First).await.is_empty());

		assert!(
			!ReplayAll().await.iter().any(|(Terminal, _)| *Terminal == First)
		);

		assert!(Append(First, b"after-clear").await);

		assert_eq!(Snapshot(First).await, b"after-clear".to_vec());

		assert!(Start(First).await.is_empty());

		// Exit cleanup forgets the entry; a fresh append buffers until Start.
		Forget(First).await;

		assert!(Snapshot(First).await.is_empty());

		assert!(!Append(First, b"fresh").await);

		assert_eq!(Start(First).await, b"fresh".to_vec());

		// Concurrent Start + appends: every chunk is delivered exactly once,
		// either in the Start replay or as a live emit (Append returned true).
		Register(Fourth, false).await;

		let mut AppendTasks = Vec::new();

		for Index in 0..64u32 {
			AppendTasks.push(tokio::spawn(async move {
				let Chunk = format!("[{Index:02}]");

				(Index, Append(Fourth, Chunk.as_bytes()).await)
			}));
		}

		let StartTask = tokio::spawn(async move { Start(Fourth).await });

		let Replay = StartTask.await.unwrap();

		let mut Results: Vec<(u32, bool)> = Vec::with_capacity(64);

		for Task in AppendTasks {
			Results.push(Task.await.unwrap());
		}

		for &(Index, Live) in &Results {
			let Chunk = format!("[{Index:02}]");

			let InReplay = Replay
				.windows(Chunk.len())
				.any(|Window| Window == Chunk.as_bytes());

			assert!(
				Live ^ InReplay,
				"chunk {Index} live={Live} replay={InReplay}"
			);
		}

		assert_eq!(Results.len(), 64);
	}
}

use std::sync::OnceLock;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use tokio::sync::oneshot;

use super::{
	MaxBufferedBytes::Const as MaxBufferedBytes,
	ReplayShard::{ReplayCommand, ReplayEvent, ReplayShard},
};
