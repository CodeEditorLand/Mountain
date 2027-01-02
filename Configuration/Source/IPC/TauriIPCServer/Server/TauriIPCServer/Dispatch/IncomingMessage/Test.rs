//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::IncomingMessage::Test:: listener fanout payload and lock tests
//! listener fanout payload and lock tests
//!
//! ## Contract
//!
//! - `ReactorTauriFanout` on: every listener receives an `Arc` pointing at the
//!   same `serde_json::Value` allocation, callbacks run outside the listener
//!   read latch (a callback may update the same channel without deadlocking),
//!   and a failing listener is reported without stopping later listeners.
//! - `ReactorTauriFanout` off: `ListenerCallback` still takes an owned
//!   `serde_json::Value`, each listener receives its own deep clone, and a
//!   failing listener does not stop later listeners.
//!
//! ## Limits
//!
//! - Pure listener-map tests: they drive `Fanout::Fn` directly and do not
//!   construct a Tauri server, emit events or capture `dev_log!` output.

#[cfg(feature = "ReactorTauriFanout")]
mod SharedPayload {
	use std::sync::{
		Arc,
		Mutex,
		atomic::{AtomicUsize, Ordering},
		mpsc,
	};

	use bbtree::BBTreeMap;
	use serde_json::{Value, json};

	use super::super::super::Fanout;
	use crate::IPC::TauriIPCServer::Server::ListenerCallback::ServerListenerCallbackType as ListenerCallback;

	type Listeners = BBTreeMap<String, Vec<ListenerCallback>>;

	fn register(
		listeners: &Listeners,

		channel: &str,

		callback: ListenerCallback,
	) {
		let _ = listeners.update_or_insert(
			channel.to_string(),
			vec![callback],
			|_, channel_listeners, new| {
				channel_listeners.extend(new);
			},
		);
	}

	/// Every listener receives an `Arc` to the same `Value` allocation: one
	/// `Arc::new` per message, a refcount bump per listener, and no deep clone
	/// of the JSON payload.
	#[test]
	fn listeners_share_one_arc_payload() {
		let pointers = Arc::new(Mutex::new(Vec::new()));

		let strong_counts = Arc::new(Mutex::new(Vec::new()));

		let calls = Arc::new(AtomicUsize::new(0));

		let listeners = Listeners::new();

		for index in 0..2usize {
			let pointers = Arc::clone(&pointers);

			let strong_counts = Arc::clone(&strong_counts);

			let calls = Arc::clone(&calls);

			register(&listeners, "channel", {
				let Eliminated: ListenerCallback = Arc::new(
					move |payload: Arc<Value>| -> Result<(), String> {
						pointers
							.lock()
							.expect("pointer log")
							.push(Arc::as_ptr(&payload) as usize);

						strong_counts
							.lock()
							.expect("strong count log")
							.push(Arc::strong_count(&payload));

						assert_eq!((&*payload)["message"], json!("hello"));

						assert_eq!((&*payload)["items"][index], json!(index));

						calls.fetch_add(1, Ordering::SeqCst);

						Ok(())
					},
				);

				Eliminated
			});
		}

		Fanout::Fn(
			&listeners,
			"channel",
			json!({ "items": [0, 1], "message": "hello" }),
			|_| {},
		);

		assert_eq!(calls.load(Ordering::SeqCst), 2);

		let pointers = pointers.lock().expect("pointer log");

		assert_eq!(pointers.len(), 2);

		assert_ne!(pointers[0], 0);

		assert_eq!(
			pointers[0], pointers[1],
			"both listeners must see the same Arc payload allocation"
		);

		assert_eq!(
			&*strong_counts.lock().expect("strong count log"),
			&[2, 2],
			"one handle in Fanout plus one per-listener handle; no payload clones"
		);
	}

	/// A callback may update the same channel it was invoked for: the fanout
	/// releases the listener read latch before invoking callbacks, so the
	/// re-entrant write completes instead of deadlocking.
	#[test]
	fn callback_runs_outside_listener_read_latch() {
		let listeners = Arc::new(Listeners::new());

		let (done, finished) = mpsc::channel();

		let done = Arc::new(Mutex::new(done));

		let reentrant_listeners = Arc::clone(&listeners);

		register(&listeners, "channel", {
			let Eliminated: ListenerCallback =
				Arc::new(move |payload: Arc<Value>| -> Result<(), String> {
					assert!(
						reentrant_listeners
							.update_or_insert(
								"channel".to_string(),
								Vec::new(),
								|_, channel_listeners, _| {
									channel_listeners.push({
										let Eliminated: ListenerCallback =
											Arc::new(|_| Ok(()));

										Eliminated
									});
								},
							)
							.is_ok()
					);

					assert_eq!(
						reentrant_listeners
							.read("channel", |_, channel_listeners| {
								channel_listeners.len()
							}),
						Some(2),
						"callback must be able to re-lock and update listeners"
					);

					assert_eq!((&*payload)["message"], json!("hello"));

					done.lock()
						.expect("completion sender")
						.send(())
						.expect("report re-entrant callback");

					Ok(())
				});

			Eliminated
		});

		let dispatch_listeners = Arc::clone(&listeners);

		let worker = std::thread::spawn(move || {
			Fanout::Fn(
				&dispatch_listeners,
				"channel",
				json!({ "message": "hello" }),
				|_| {},
			);
		});

		finished.recv_timeout(std::time::Duration::from_secs(5)).expect(
			"callback must re-enter the listener map without deadlocking",
		);

		worker.join().expect("fanout thread");

		assert_eq!(
			listeners.read("channel", |_, channel_listeners| {
				channel_listeners.len()
			}),
			Some(2)
		);
	}

	/// A failing listener is reported once through the error sink, and the
	/// next listener still runs with the same shared payload.
	#[test]
	fn failing_listener_is_reported_and_isolated() {
		let calls = Arc::new(Mutex::new(Vec::new()));

		let listeners = Listeners::new();

		let failing_calls = Arc::clone(&calls);

		register(&listeners, "channel", {
			let Eliminated: ListenerCallback =
				Arc::new(move |_: Arc<Value>| -> Result<(), String> {
					failing_calls.lock().expect("call log").push("failing");

					Err("boom".to_string())
				});

			Eliminated
		});

		let healthy_calls = Arc::clone(&calls);

		register(&listeners, "channel", {
			let Eliminated: ListenerCallback =
				Arc::new(move |payload: Arc<Value>| -> Result<(), String> {
					healthy_calls.lock().expect("call log").push("healthy");

					assert_eq!((&*payload)["message"], json!("hello"));

					Ok(())
				});

			Eliminated
		});

		let errors = Arc::new(Mutex::new(Vec::new()));

		let error_sink = Arc::clone(&errors);

		Fanout::Fn(
			&listeners,
			"channel",
			json!({ "message": "hello" }),
			move |error| {
				error_sink.lock().expect("error log").push(error);
			},
		);

		assert_eq!(&*calls.lock().expect("call log"), &["failing", "healthy"]);

		assert_eq!(&*errors.lock().expect("error log"), &["boom"]);
	}

	/// A channel with no listeners invokes no callback and reports no listener
	/// error.
	#[test]
	fn missing_channel_reports_no_listener_error() {
		let listeners = Listeners::new();

		let errors = Arc::new(Mutex::new(Vec::new()));

		let error_sink = Arc::clone(&errors);

		Fanout::Fn(
			&listeners,
			"missing",
			json!({ "message": "hello" }),
			move |error| {
				error_sink.lock().expect("error log").push(error);
			},
		);

		assert!(errors.lock().expect("error log").is_empty());
	}

	/// A failing listener is recorded as a `Failed` outcome with a bounded gap
	/// naming the channel and error, while the next listener still runs.
	#[test]
	fn failing_listener_is_recorded_as_gap() {
		use super::super::super::Fanout::Diagnostics;

		let Before = Diagnostics::Snapshot();

		let listeners = Listeners::new();

		register(&listeners, "diag-listener-failure", {
			let Eliminated: ListenerCallback =
				Arc::new(|_: Arc<Value>| Err("boom-diag".to_string()));

			Eliminated
		});

		let errors = Arc::new(Mutex::new(Vec::new()));

		let error_sink = Arc::clone(&errors);

		Fanout::Fn(
			&listeners,
			"diag-listener-failure",
			json!({ "message": "hello" }),
			move |error| {
				error_sink.lock().expect("error log").push(error);
			},
		);

		assert_eq!(&*errors.lock().expect("error log"), &["boom-diag"]);

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.failed >= Before.metrics.failed + 1);

		let Gap = After
			.last_gaps
			.iter()
			.find(|Gap| Gap.channel == "diag-listener-failure")
			.expect("listener failure gap recorded");

		assert_eq!(Gap.kind, Diagnostics::GapKind::ListenerFailed);

		assert!(Gap.detail.contains("boom-diag"));
	}

	/// A channel with no listeners is a dropped message with a `NoListeners`
	/// gap rather than only a dev-log line.
	#[test]
	fn missing_channel_is_recorded_as_dropped_gap() {
		use super::super::super::Fanout::Diagnostics;

		let Before = Diagnostics::Snapshot();

		Fanout::Fn(
			&Listeners::new(),
			"diag-missing-channel",
			json!({ "message": "hello" }),
			|_| {},
		);

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.dropped >= Before.metrics.dropped + 1);

		assert_eq!(
			After
				.last_gaps
				.iter()
				.find(|Gap| Gap.channel == "diag-missing-channel")
				.expect("no listeners gap recorded")
				.kind,
			Diagnostics::GapKind::NoListeners
		);
	}

	/// A successful fanout counts delivered without a gap, and a local
	/// recorder proves the gap ring stays bounded with evictions counted.
	#[test]
	fn successful_fanout_counts_delivered_and_gap_ring_is_bounded() {
		use super::super::super::Fanout::Diagnostics;

		let listeners = Listeners::new();

		register(&listeners, "diag-delivered-channel", {
			let Eliminated: ListenerCallback = Arc::new(|_: Arc<Value>| Ok(()));

			Eliminated
		});

		let Before = Diagnostics::Snapshot();

		Fanout::Fn(
			&listeners,
			"diag-delivered-channel",
			json!({ "message": "hello" }),
			|_| {},
		);

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.delivered >= Before.metrics.delivered + 1);

		assert!(
			!After
				.last_gaps
				.iter()
				.any(|Gap| Gap.channel == "diag-delivered-channel")
		);

		let Recorder = Diagnostics::New();

		let Extra = 6u64;

		for Index in 0..(Diagnostics::GAP_CAPACITY as u64 + Extra) {
			Recorder.RecordListenerFailure(
				&format!("diag-channel-{Index}"),
				"boom",
			);
		}

		let Snapshot = Recorder.Snapshot();

		assert_eq!(
			Snapshot.metrics.failed,
			Diagnostics::GAP_CAPACITY as u64 + Extra
		);

		assert_eq!(Snapshot.last_gaps.len(), Diagnostics::GAP_CAPACITY);

		assert_eq!(Snapshot.gaps_evicted, Extra);
	}
}

#[cfg(not(feature = "ReactorTauriFanout"))]
mod DefaultPath {
	use std::sync::{Arc, Mutex};

	use bbtree::BBTreeMap;
	use serde_json::{Value, json};

	use super::super::super::Fanout;
	use crate::IPC::TauriIPCServer::Server::ListenerCallback::ServerListenerCallbackType as ListenerCallback;

	type Listeners = BBTreeMap<String, Vec<ListenerCallback>>;

	fn register(
		listeners: &Listeners,

		channel: &str,

		callback: ListenerCallback,
	) {
		let _ = listeners.update_or_insert(
			channel.to_string(),
			vec![callback],
			|_, channel_listeners, new| {
				channel_listeners.extend(new);
			},
		);
	}

	/// Default mode keeps the original boxed `Fn(Value)` callback type and
	/// per-listener deep clones: a listener mutating its owned payload does
	/// not affect the next listener, and a failing listener does not stop the
	/// next one.
	#[test]
	fn default_listener_still_owns_its_deep_cloned_payload() {
		// Compiles only while the default callback is the original boxed
		// `Fn(Value)`; the `ReactorTauriFanout` callback takes `Arc<Value>`.
		fn takes_owned_value(
			callback: ListenerCallback,
		) -> Box<dyn Fn(Value) -> Result<(), String> + Send + Sync> {
			callback
		}

		let calls = Arc::new(Mutex::new(Vec::new()));

		let first_calls = Arc::clone(&calls);

		let first = takes_owned_value(Box::new(
			move |mut payload: Value| -> Result<(), String> {
				first_calls.lock().expect("call log").push("first");

				assert_eq!(payload["message"], json!("hello"));

				payload["message"] = json!("changed");

				Err("boom".to_string())
			},
		));

		let second_calls = Arc::clone(&calls);

		let second: ListenerCallback =
			Box::new(move |payload: Value| -> Result<(), String> {
				second_calls.lock().expect("call log").push("second");

				assert_eq!(
					payload["message"],
					json!("hello"),
					"second listener must see the unmodified payload"
				);

				Ok(())
			});

		let listeners = Listeners::new();

		register(&listeners, "channel", first);

		register(&listeners, "channel", second);

		Fanout::Fn(&listeners, "channel", json!({ "message": "hello" }));

		assert_eq!(&*calls.lock().expect("call log"), &["first", "second"]);
	}
}
