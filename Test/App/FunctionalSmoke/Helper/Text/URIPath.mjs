/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Text/URIPath.mjs: Converts a file URI to a filesystem path.
 *
 * @module Test/App/FunctionalSmoke/Helper/Text/URIPath
 */

import { fileURLToPath } from "node:url";

export default (uri) => {
	try {
		return fileURLToPath(String(uri));
	} catch {
		return "";
	}
};
