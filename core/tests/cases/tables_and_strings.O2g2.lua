local function pack(...)
	return {n = select("#", ...), ...}
end
local function minMax(...)
	local args = pack(...)
	local lo = (1 / 0)
	local hi = (-1 / 0)
	for i = 1, args.n do
		lo = math.min(lo, args[i])
		hi = math.max(hi, args[i])
	end
	return lo, hi
end
local v1 = {}
v1.volume = 0.8
v1.keybinds = {jump = "Space", sprint = "LeftShift"}
v1.tags = {"fast", "quiet"}
v1[10] = "ten"
local lo, hi = minMax(4, 8, 15, 16, 23, 42)
local summary = `range {lo}..{hi}, volume {v1.volume * 100}%`
print(summary, #v1.tags, v1.keybinds.jump, v1[10])
local parts = {}
for name, key in pairs(v1.keybinds) do
	parts[#parts + 1] = name .. "=" .. key
end
table.sort(parts)
print(table.concat(parts, ", "):upper())
