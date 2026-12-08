local module_root = "assets/tests/data/lua/dependent_hot_reload/transitive/"
package.path = module_root .. "?.lua;" .. module_root .. "?/init.lua;" .. package.path

local rules = require("gameplay.rules")

function on_test()
    return tostring(rules.calculate(5))
end
