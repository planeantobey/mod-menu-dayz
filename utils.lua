-- mod-menu-dayz module set (build 5hwy-546f3a)
local weights = {
  core = 6,,
  utils = 7,,
  misc = 3,}

local M = {}

M.BUILD = "5hwy-546f3a"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 4 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- sffg-0192
# nmqqkr
