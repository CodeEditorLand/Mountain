//! # LibraryMountain::IPC::ReactorObservation::Invocation: per-invocation coverage handoff
//!
//! ## Contract
//!
//! - `Token::New(command)` creates one handoff token for a single dispatch of
//!   `command`.
//! - `Scope(token, operation)` publishes `token` as the active invocation for
//!   the duration of `operation` (the spawned dispatch future) so the coverage
//!   fallback can mark it with `Mark(command)` when it actually handled the
//!   command.
//! - `Mark(command)` marks the active token handled when it names `command`; it
//!   is a no-op outside `Scope` or for another command.
//! - `Remember(command, attributes)` stores the attributes the coverage
//!   fallback recorded for the active invocation on its token when the token
//!   names `command`; `Token::ObservedAttributes` returns them so the
//!   dispatcher's OTLP span can attach this call's own labels before the
//!   wrapper's `Record::Invoke` runs. It is a no-op outside `Scope` or for
//!   another command.
//! - `Publish(token)` is called by the dispatcher on the caller's task after
//!   the dispatch result arrives. When `token` was marked, it appends one
//!   receipt keyed by `(tokio::task::try_id(), command)` to a bounded
//!   process-wide receipt queue (capacity 256, oldest evicted first).
//! - `Consume(command)` is called by `Record::Invoke`: when a receipt for the
//!   current task and `command` exists it removes the receipt and returns
//!   `true`, telling the wrapper that the coverage fallback already recorded
//!   this invocation and that no native observation must be added.
//!
//! ## Limits
//!
//! - In-process and non-durable. Receipts are transient: one is created only
//!   when the coverage fallback actually handled an invocation, and it is
//!   consumed by the wrapper's `Record::Invoke` on the same task.
//! - A receipt left unconsumed (a caller that never invokes `Record::Invoke`)
//!   is keyed by its task id and is evicted oldest-first at capacity; it can
//!   never match another Tokio task.
//! - Outside a Tokio task `try_id()` is `None`; receipts still match on command
//!   for the same non-task caller.

use std::{
	collections::VecDeque,
	future::Future,
	sync::{
		Arc,
		Mutex,
		MutexGuard,
		OnceLock,
		atomic::{AtomicBool, Ordering},
	},
};

use super::SpanAttributes::SpanAttributes;

/// Maximum unconsumed coverage receipts retained process-wide.
pub const RECEIPT_CAPACITY:usize = 256;

/// Per-invocation handoff token shared between the caller task and its
/// spawned dispatch task.
#[derive(Debug)]
pub struct Token {
	/// Command this token was created for.
	command:String,

	/// Set when the coverage fallback recorded this invocation.
	handled:AtomicBool,

	/// Attributes the coverage fallback recorded for this invocation, if any.
	observed:Mutex<Option<SpanAttributes>>,
}

impl Token {
	/// Build a token for one dispatch of `command`.
	pub fn New(command:&str) -> Arc<Self> {
		Arc::new(Self {
			command:command.to_string(),

			handled:AtomicBool::new(false),

			observed:Mutex::new(None),
		})
	}

	/// Whether the coverage fallback recorded this invocation.
	pub fn Handled(&self) -> bool { self.handled.load(Ordering::Acquire) }

	/// Command this token was created for.
	pub fn Command(&self) -> &str { &self.command }

	/// Attributes the coverage fallback recorded for this invocation, if any.
	pub fn ObservedAttributes(&self) -> Option<SpanAttributes> {
		*self.observed.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
	}

	/// Mark this invocation handled by the coverage fallback.
	fn Mark(&self) { self.handled.store(true, Ordering::Release); }

	/// Remember the attributes the coverage fallback recorded for this
	/// invocation.
	fn Remember(&self, Attributes:SpanAttributes) {
		let mut Observed = self
			.observed
			.lock()
			.unwrap_or_else(|poisoned| poisoned.into_inner());

		*Observed = Some(Attributes);
	}
}

tokio::task_local! {
	/// The dispatch invocation currently executing in this task.
	static ACTIVE:Arc<Token>;
}

/// Run `Operation` with `Token` published as the active invocation.
pub async fn Scope<F:Future>(Token:Arc<Token>, Operation:F) -> F::Output {
	ACTIVE.scope(Token, Operation).await
}

/// Mark the active invocation handled by the coverage fallback when it names
/// `Command`; a no-op outside `Scope` or for another command.
pub fn Mark(Command:&str) {
	let _ = ACTIVE.try_with(|Token| {
		if Token.command == Command {
			Token.Mark();
		}
	});
}

/// Remember the attributes the coverage fallback recorded on the active
/// invocation token when it names `Command`; a no-op outside `Scope` or for
/// another command.
pub fn Remember(Command:&str, Attributes:SpanAttributes) {
	let _ = ACTIVE.try_with(|Token| {
		if Token.command == Command {
			Token.Remember(Attributes);
		}
	});
}

/// One handled-invocation receipt awaiting the wrapper's `Record::Invoke`.
struct Receipt {
	/// Tokio task that received the dispatch result.
	task:Option<tokio::task::Id>,

	/// Command handled by the coverage fallback.
	command:String,
}

/// Bounded receipt queue with its eviction counter.
struct Pending {
	/// Unconsumed receipts, oldest first.
	receipts:VecDeque<Receipt>,

	/// Receipts evicted at capacity.
	evicted:u64,
}

/// Process-wide bounded receipt queue.
static RECEIPTS:OnceLock<Mutex<Pending>> = OnceLock::new();

/// Lock the receipt queue, initializing it once and recovering poisoning.
fn Receipts() -> MutexGuard<'static, Pending> {
	RECEIPTS
		.get_or_init(|| {
			Mutex::new(Pending { receipts:VecDeque::new(), evicted:0 })
		})
		.lock()
		.unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Publish one handled-invocation receipt for the current caller task when
/// `Token` was marked by the coverage fallback; a no-op otherwise.
pub fn Publish(Token:&Token) {
	if !Token.Handled() {
		return;
	}

	let mut Pending = Receipts();

	if Pending.receipts.len() >= RECEIPT_CAPACITY {
		let _ = Pending.receipts.pop_front();

		Pending.evicted = Pending.evicted.saturating_add(1);
	}

	Pending.receipts.push_back(Receipt {
		task:tokio::task::try_id(),
		command:Token.command.clone(),
	});
}

/// Consume a receipt for `Command` on the current task, returning whether the
/// coverage fallback already recorded this invocation.
pub fn Consume(Command:&str) -> bool {
	let task = tokio::task::try_id();

	let mut Pending = Receipts();

	let Position = Pending
		.receipts
		.iter()
		.position(|Receipt| Receipt.command == Command && Receipt.task == task);

	match Position {
		Some(Index) => {
			let _ = Pending.receipts.remove(Index);

			true
		},

		None => false,
	}
}

/// Number of unconsumed receipts currently retained (diagnostics and tests).
pub fn PendingCount() -> usize { Receipts().receipts.len() }

/// Cumulative receipts evicted at capacity (diagnostics and tests).
pub fn Evicted() -> u64 { Receipts().evicted }
