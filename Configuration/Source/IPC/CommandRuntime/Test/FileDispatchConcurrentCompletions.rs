//! # LibraryMountain::IPC::CommandRuntime::Test::FileDispatchConcurrentCompletions: concurrent reads keep their own replies

#[test]
fn Fn() {
	super::Support::Run(async {
		use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
		use serde_json::{Value, json};

		use super::{super::Dispatch, Support};

		let Dir = Support::Fn("concurrent");

		let mut Tasks = Vec::new();

		for Index in 0..16u8 {
			let File = Dir.join(format!("file-{}.txt", Index));

			let Payload = format!("payload-{}", Index);

			std::fs::write(&File, &Payload).unwrap();

			let PathText = File.to_string_lossy().into_owned();

			Tasks.push(tokio::spawn(async move {
				(
					Index,

					Payload,

					Dispatch::Try::Fn::<Slice::File>(
						Store::Foundation::Vocabulary::IPC::File::Read_File::Const,

						&[json!(PathText)],
					)
					.await,
				)
			}));
		}

		for Task in Tasks {
			let (Index, Payload, Outcome) = Task.await.expect("dispatch task");

			let Value =
				Outcome.expect("fast path handled").expect("read succeeded");

			assert_eq!(
				B64.decode(
					Value
						.get("buffer")
						.and_then(Value::as_str)
						.expect("buffer string")
				)
				.unwrap(),
				Payload.as_bytes(),
				"file {Index}"
			);
		}

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;
