//! # Build::Reactor::Digest: SHA-256 content digests for the script reactor

/// Format tag mixed into every unit digest. Bump it whenever the manifest
/// format or the reactor's output semantics change.
const FORMAT:&str = "land-script-reactor/1";

/// The transpiler source is part of every unit digest, so an edit to the OXC
/// pipeline or its options invalidates every cached unit without a manual
/// version bump.
const TRANSPILER:&str = include_str!("../Transpile.rs");

/// The content digest of one script unit: format version, extension (`.ts`
/// and `.cts` compile differently), transpiler source and source bytes.
pub(super) fn Unit(Extension:&str, Source:&[u8]) -> String {

	let mut Input = Vec::with_capacity(Source.len() + 128);

	Input.extend_from_slice(FORMAT.as_bytes());

	Input.push(0);

	Input.extend_from_slice(Extension.as_bytes());

	Input.push(0);

	Input.extend_from_slice(&Fn(TRANSPILER.as_bytes()));

	Input.extend_from_slice(Source);

	Hex(&Input)
}

/// Lower-case hex SHA-256 of `Bytes`.
pub(super) fn Hex(Bytes:&[u8]) -> String {

	let Digest = Fn(Bytes);

	let mut Out = String::with_capacity(64);

	for Byte in Digest {
		let _ = write!(Out, "{Byte:02x}");
	}

	Out
}

/// SHA-256 of `Bytes` (FIPS 180-4).
fn Fn(Bytes:&[u8]) -> [u8; 32] {

	let mut State:[u32; 8] = [
		0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C,

		0x1F83D9AB, 0x5BE0CD19,
	];

	let Bits = (Bytes.len() as u64).wrapping_mul(8);

	let mut Padded = Vec::with_capacity(Bytes.len() + 72);

	Padded.extend_from_slice(Bytes);

	Padded.push(0x80);

	while Padded.len() % 64 != 56 {
		Padded.push(0);
	}

	Padded.extend_from_slice(&Bits.to_be_bytes());

	for Chunk in Padded.chunks_exact(64) {
		let mut Words = [0u32; 64];

		for (Index, Word) in Chunk.chunks_exact(4).enumerate() {
			Words[Index] =
				u32::from_be_bytes([Word[0], Word[1], Word[2], Word[3]]);
		}

		for Index in 16..64 {
			let Small0 = Words[Index - 15].rotate_right(7)

				^ Words[Index - 15].rotate_right(18)

				^ (Words[Index - 15] >> 3);

			let Small1 = Words[Index - 2].rotate_right(17)

				^ Words[Index - 2].rotate_right(19)

				^ (Words[Index - 2] >> 10);

			Words[Index] = Words[Index - 16]
				.wrapping_add(Small0)
				.wrapping_add(Words[Index - 7])
				.wrapping_add(Small1);
		}

		let [mut A, mut B, mut C, mut D, mut E, mut F, mut G, mut H] = State;

		for Index in 0..64 {
			let Big1 =
				E.rotate_right(6) ^ E.rotate_right(11) ^ E.rotate_right(25);

			let Choice = (E & F) ^ ((!E) & G);

			let Temp1 = H
				.wrapping_add(Big1)
				.wrapping_add(Choice)
				.wrapping_add(K[Index])
				.wrapping_add(Words[Index]);

			let Big0 =
				A.rotate_right(2) ^ A.rotate_right(13) ^ A.rotate_right(22);

			let Majority = (A & B) ^ (A & C) ^ (B & C);

			let Temp2 = Big0.wrapping_add(Majority);

			H = G;

			G = F;

			F = E;

			E = D.wrapping_add(Temp1);

			D = C;

			C = B;

			B = A;

			A = Temp1.wrapping_add(Temp2);
		}

		State[0] = State[0].wrapping_add(A);

		State[1] = State[1].wrapping_add(B);

		State[2] = State[2].wrapping_add(C);

		State[3] = State[3].wrapping_add(D);

		State[4] = State[4].wrapping_add(E);

		State[5] = State[5].wrapping_add(F);

		State[6] = State[6].wrapping_add(G);

		State[7] = State[7].wrapping_add(H);
	}

	let mut Out = [0u8; 32];

	for (Index, Word) in State.iter().enumerate() {
		Out[Index * 4..Index * 4 + 4].copy_from_slice(&Word.to_be_bytes());
	}

	Out
}

/// SHA-256 round constants: the first 32 bits of the fractional parts of the
/// cube roots of the first 64 primes.
const K:[u32; 64] = [
	0x428A2F98, 0x71374491, 0xB5C0FBCF, 0xE9B5DBA5, 0x3956C25B, 0x59F111F1,

	0x923F82A4, 0xAB1C5ED5, 0xD807AA98, 0x12835B01, 0x243185BE, 0x550C7DC3,

	0x72BE5D74, 0x80DEB1FE, 0x9BDC06A7, 0xC19BF174, 0xE49B69C1, 0xEFBE4786,

	0x0FC19DC6, 0x240CA1CC, 0x2DE92C6F, 0x4A7484AA, 0x5CB0A9DC, 0x76F988DA,

	0x983E5152, 0xA831C66D, 0xB00327C8, 0xBF597FC7, 0xC6E00BF3, 0xD5A79147,

	0x06CA6351, 0x14292967, 0x27B70A85, 0x2E1B2138, 0x4D2C6DFC, 0x53380D13,

	0x650A7354, 0x766A0ABB, 0x81C2C92E, 0x92722C85, 0xA2BFE8A1, 0xA81A664B,

	0xC24B8B70, 0xC76C51A3, 0xD192E819, 0xD6990624, 0xF40E3585, 0x106AA070,

	0x19A4C116, 0x1E376C08, 0x2748774C, 0x34B0BCB5, 0x391C0CB3, 0x4ED8AA4A,

	0x5B9CCA4F, 0x682E6FF3, 0x748F82EE, 0x78A5636F, 0x84C87814, 0x8CC70208,

	0x90BEFFFA, 0xA4506CEB, 0xBEF9A3F7, 0xC67178F2,
];

use std::fmt::Write as _;
