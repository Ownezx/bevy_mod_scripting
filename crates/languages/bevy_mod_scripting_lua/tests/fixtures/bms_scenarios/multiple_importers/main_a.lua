local module_root = "assets/tests/data/lua/dependent_hot_reload/multiple_importers/"
package.path = module_root .. "?.lua;" .. module_root .. "?/init.lua;" .. package.path
local math = require("shared.math")
function on_test()
    return tostring(math.double(5))
end
