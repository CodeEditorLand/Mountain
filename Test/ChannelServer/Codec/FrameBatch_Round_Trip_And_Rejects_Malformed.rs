//! # LibraryMountain::Test::ChannelServer::Codec::FrameBatch_Round_Trip_And_Rejects_Malformed: FrameBatch_Round_Trip_And_Rejects_Malformed

#[test]
fn Fn() {
	let Frames = vec![vec![1, 2, 3], vec![4], vec![5, 6]];

	let Encoded = FrameBatch::Encode(&Frames).expect("encode");

	assert_eq!(Encoded, "AAAAAwECAwAAAAEEAAAAAgUG");

	assert_eq!(FrameBatch::Decode(&Encoded).expect("decode"), Frames);

	assert_eq!(FrameBatch::Encode(&[]).expect("empty encode"), "");

	assert!(FrameBatch::Decode("").expect("empty decode").is_empty());

	assert!(FrameBatch::Decode("%%% not base64 %%%").is_err());

	assert!(FrameBatch::Decode(&STANDARD.encode([0u8, 0, 0])).is_err());

	assert!(
		FrameBatch::Decode(&STANDARD.encode([0u8, 0, 0, 5, 1, 2])).is_err()
	);

	assert!(FrameBatch::Decode(&STANDARD.encode([0u8, 0, 0, 0])).is_err());

	assert!(
		FrameBatch::Decode(&STANDARD.encode([0u8, 0, 0, 1, 9, 0])).is_err()
	);

	let mut Too_Many: Vec<u8> = Vec::new();

	for _ in 0..=Max_Items {
		Too_Many.extend_from_slice(&[0, 0, 0, 1, 9]);
	}

	assert!(FrameBatch::Decode(&STANDARD.encode(&Too_Many)).is_err());

	let mut Too_Big: Vec<u8> = Vec::new();

	Too_Big.extend_from_slice(&((Max_Bytes + 1) as u32).to_be_bytes());

	Too_Big.extend_from_slice(&vec![9u8; Max_Bytes + 1]);

	assert!(FrameBatch::Decode(&STANDARD.encode(&Too_Big)).is_err());

	let Batch_Reply =
		ChannelReply { frame: None, batch: Some(Encoded.clone()) };

	assert_eq!(
		serde_json::to_value(&Batch_Reply).expect("serialize batch reply"),
		json!({ "batch": Encoded })
	);

	let Single_Reply = ChannelReply { frame: Some(vec![1, 2]), batch: None };

	assert_eq!(
		serde_json::to_value(&Single_Reply).expect("serialize single reply"),
		json!({ "frame": [1, 2] })
	);

	let Empty_Reply = ChannelReply { frame: None, batch: None };

	assert_eq!(
		serde_json::to_value(&Empty_Reply).expect("serialize empty reply"),
		json!({})
	);
}

const Max_Items: usize =
	Common::Generated::TransportPolicy::TAURI_COALESCE_MAX_ITEMS;

const Max_Bytes: usize =
	Common::Generated::TransportPolicy::TAURI_COALESCE_MAX_BYTES;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::json;
use LibraryMountain::IPC::ChannelServer::Contract::{
	ChannelReply::ContractChannelReply as ChannelReply,
	FrameBatch,
};
