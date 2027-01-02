/**
 * # Mountain/Test/App/FunctionalSmoke/Prettier/CountTextOccurrences.mjs: Counts non-overlapping occurrences of a needle in a string.
 *
 * @module Test/App/FunctionalSmoke/Prettier/CountTextOccurrences
 */

export default (text, needle) => {
	const haystack = String(text ?? "");
	const search = String(needle ?? "");
	if (!search) return 0;
	let count = 0;
	let position = 0;
	while ((position = haystack.indexOf(search, position)) !== -1) {
		count += 1;
		position += search.length;
	}
	return count;
};
