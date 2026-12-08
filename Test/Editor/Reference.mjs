// # Test::Editor::Reference: the original TypeScript as the oracle
//
// ## What this is
//
// Loads the upstream `position.ts` exactly as Microsoft ships it, runs one
// vector of position pairs through `Position.isBefore` and
// `Position.isBeforeOrEqual`, and prints the results as JSON.
//
// ## Why it exists
//
// The expected value of a parity test must not come from the pipeline
// under test. `position.ts` has no imports, so Node's type stripper can
// execute the file directly: the oracle is the reference implementation,
// with no port, no shim and no approximation. A Rust test compares the
// generated implementation against this output.
//
// ## What it refuses
//
// - A copied or re-typed reference: the file is loaded, never reproduced.
// - A silent skip: a missing source or vector file is a thrown error, so a
//   broken harness fails the test instead of passing it vacuously.
//
// Usage:
//   node --experimental-strip-types Reference.mjs <position.ts> <Vector.json>

import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const [Source, Vector] = process.argv.slice(2);

if (!Source || !Vector) {
	throw new Error("usage: Reference.mjs <position.ts> <Vector.json>");
}

const { Position } = await import(pathToFileURL(Source).href);

const { Pair } = JSON.parse(readFileSync(Vector, "utf8"));

const Result = Pair.map(([Left, Right]) => {
	const A = new Position(Left[0], Left[1]);
	const B = new Position(Right[0], Right[1]);

	const With = A.with(2, 3);
	const Delta = A.delta(1, 2);
	const Clone = A.clone();

	return {
		Pair: [Left, Right],
		IsBefore: Position.isBefore(A, B),
		IsBeforeOrEqual: Position.isBeforeOrEqual(A, B),
		Compare: Position.compare(A, B),
		With: [With.lineNumber, With.column],
		Delta: [Delta.lineNumber, Delta.column],
		Clone: [Clone.lineNumber, Clone.column],
		ToString: A.toString(),
		ToJSON: [A.toJSON().lineNumber, A.toJSON().column],
		Equals: Position.equals(A, B),
		EqualsNulls: Position.equals(null, null),
		EqualsOneNull: Position.equals(A, null),
	};
});

process.stdout.write(`${JSON.stringify(Result, null, "\t")}\n`);
