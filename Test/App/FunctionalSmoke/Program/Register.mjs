/**
 * # Mountain/Test/App/FunctionalSmoke/Program/Register.mjs: Registers every manifest scenario check in order.
 *
 * @module Test/App/FunctionalSmoke/Program/Register
 */

import Registry from "../Scenario/Registry.mjs";
import defineCheck from "../State/DefineCheck.mjs";

export default () => {
	for (const entry of Registry)
		defineCheck(entry.id, entry.area, entry.title, entry.run, entry.meta);
};
