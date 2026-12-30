local LuauPolyfill = {}
LuauPolyfill.util = {}
local function area(p1, p2)
	return p1 * p2
end
LuauPolyfill.util.area = area
function LuauPolyfill.new(kind, w, h)
	return setmetatable({kind = kind, w = w, h = h}, {__index = LuauPolyfill})
end
function LuauPolyfill:describe()
	return self.kind .. " " .. LuauPolyfill.util.area(self.w, self.h)
end
local function parse(text)
	local v3 = tonumber(text)
	if v3 == nil then
		error("not a number: " .. text)
	end
	return v3
end
local success, result = pcall(parse, "12")
print(success, result)
local success2, result2 = pcall(parse, "twelve")
print(success2, (string.gsub(result2, "^.-: ", "")))
local v4 = {LuauPolyfill.new("square", 2, 2), LuauPolyfill.new("strip", 1, 9)}
for i, v in ipairs(v4) do
	print(i, v:describe())
end
local v5 = {a = 1}
local v6 = {}
for k, v in pairs(v5) do
	table.insert(v6, k .. "=" .. v)
end
print(table.concat(v6))
local kind = v4[3] and v4[3].kind or "none"
print(kind)
local v7
if #v4 > 1 then
	v7 = "many"
else
	v7 = "few"
end
print(v7)
