//! # LibraryMountain::Vine::Server::gRPCWeb::Tests::TrailerFrameHasFlagLengthAndStatus: trailer frame has flag length and status

#[test]
fn Trailer_Frame_Has_Flag_Length_And_Status() {
	let Frame = EncodeStatusTrailer::Fn(0, "ok");

	assert_eq!(Frame[0], 0x80);

	assert_eq!(
		(u32::from_be_bytes([Frame[1], Frame[2], Frame[3], Frame[4]]) as usize),
		Frame.len() - 5
	);

	let Text = std::str::from_utf8(&Frame[5..]).expect("utf8");

	assert!(Text.contains("grpc-status: 0\r\n"));

	assert!(Text.contains("grpc-message: ok\r\n"));
}

use super::super::Framing::EncodeStatusTrailer;
