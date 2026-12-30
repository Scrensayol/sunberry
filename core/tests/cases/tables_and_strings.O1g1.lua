local function pack(...)
	return {n = select("#", ...), ...}
end
local function minMax(...)
	local args = pack(...)
	local huge, v1 = math.huge, -math.huge
	for i = 1, args.n do
		huge = math.min(huge, args[i])
		v1 = math.max(v1, args[i])
	end
	return huge, v1
end
local v2 = {}
v2.volume = 0.8
v2.keybinds = {jump = "Space", sprint = "LeftShift"}
v2.tags = {"fast", "quiet"}
v2[10] = "ten"
local v3, v4 = minMax(4, 8, 15, 16, 23, 42)
local formatResult = `range {v3}..{v4}, volume {v2.volume * 100}%`
print(formatResult, #v2.tags, v2.keybinds.jump, v2[10])
local v5 = {}
for i, keybind in pairs(v2.keybinds) do
	v5[#v5 + 1] = i .. "=" .. keybind
end
table.sort(v5)
print(table.concat(v5, ", "):upper())
