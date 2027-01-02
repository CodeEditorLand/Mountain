/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Text/BasenameOfURI.mjs: Returns the decoded basename of a file URI.
 *
 * @module Test/App/FunctionalSmoke/Helper/Text/BasenameOfURI
 */

export default (uri) => {
	try {
		return decodeURIComponent(
			String(uri)
				.replace(/^file:\/\/\//i, "")
				.replace(/\\/g, "/")
				.split("/")
				.filter(Boolean)
				.pop() || "",
		);
	} catch {
		return "";
	}
};
