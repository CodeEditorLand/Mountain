/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Terminal/TerminalMarkerEvidence.mjs: Normalizes xterm buffer rows and evaluates typed-echo and executed-output evidence for a marker.
 *
 * @module Test/App/FunctionalSmoke/Helper/Terminal/TerminalMarkerEvidence
 */

// Normalize xterm hard-wrapped buffer rows into one logical text stream, then
// distinguish the typed `echo <marker>` command from the executed output
// (the marker printed again after the command). A wrapped typed echo alone
// must not satisfy the check: shell output or an output line plus fresh prompt is required.
export default (lines, marker) => {
	const bufferLines = Array.isArray(lines)
		? lines.map((line) => String(line ?? ""))
		: [];
	const joined = bufferLines.join("");
	const countOccurrences = (text, needle) => {
		let count = 0;
		let from = 0;
		while (needle && text) {
			const at = text.indexOf(needle, from);
			if (at < 0) break;
			count++;
			from = at + needle.length;
		}
		return count;
	};
	const typedEcho = `echo ${marker}`;
	const typedEchoIndex = joined.indexOf(typedEcho);
	const typedEchoSeen = typedEchoIndex >= 0;
	const outputAfterTypedEcho =
		(typedEchoSeen
			? joined.indexOf(marker, typedEchoIndex + typedEcho.length)
			: -1) >= 0;
	const markerOccurrences = countOccurrences(joined, marker);
	const unwrappedOutputLine = bufferLines.some(
		(line) => line.trim() === marker,
	);
	const lastMarkerIndex = joined.lastIndexOf(marker);
	const freshPromptAfterOutput = /PS\s+[^>]*>\s*$/.test(
		lastMarkerIndex >= 0
			? joined.slice(lastMarkerIndex + marker.length)
			: "",
	);
	const executedOutputSeen =
		outputAfterTypedEcho ||
		(typedEchoSeen && markerOccurrences >= 2) ||
		(unwrappedOutputLine && /PS\s+[^>]*>\s*$/.test(joined));
	return {
		executedOutputSeen,
		freshPromptAfterOutput,
		marker,
		markerOccurrences,
		normalizedTail: joined.slice(-320),
		outputAfterTypedEcho,
		typedEchoSeen,
		unwrappedOutputLine,
	};
};
