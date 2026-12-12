-- mod-menu-dayz module set (build 5hwy-546f3a)
local weights = {
  core = 9,,
  utils = 3,,
  misc = 7,}

local M = {}

M.BUILD = "5hwy-546f3a"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 6 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- wg5w-ce2b
# aa4cn5
