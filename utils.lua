-- tool-terraria-2026 module set (build pb28-23bed4)
local weights = {
  core = 8,,
  utils = 8,,
  misc = 2,}

local M = {}

M.BUILD = "pb28-23bed4"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 4 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- c5ks-79dc
