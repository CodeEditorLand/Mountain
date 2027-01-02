/**
 * # Mountain/Test/App/FunctionalSmoke/CommandLine/Log.mjs: Writes terminal log lines unless JSON report mode is selected.
 *
 * @module Test/App/FunctionalSmoke/CommandLine/Log
 */

import opts from "../Value/Options.mjs";

export default (...a) => {
	if (!opts.JSON) console.log(...a);
};
