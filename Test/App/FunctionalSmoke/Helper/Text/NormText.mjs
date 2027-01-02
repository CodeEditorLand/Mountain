/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Text/NormText.mjs: Normalizes CRLF text to LF.
 *
 * @module Test/App/FunctionalSmoke/Helper/Text/NormText
 */

export default (t) => {
	return String(t ?? "").replace(/\r\n/g, "\n");
};
