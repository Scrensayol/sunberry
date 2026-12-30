local class = {}
class.util = {}
local function area(p1, p2)
	return p1 * p2
end
class.util.area = area
function class.new(kind, w, h)
	return setmetatable({kind = kind, w = w, h = h}, {__index = class})
end
function class:describe()
	return self.kind .. " " .. class.util.area(self.w, self.h)
end
local function parse(p3)
	local num = tonumber(p3)
	if num == nil then
		error("not a number: " .. p3)
	end
	return num
end
local success, result = pcall(parse, "12")
print(success, result)
local success2, result2 = pcall(parse, "twelve")
print(success2, (string.gsub(result2, "^.-: ", "")))
local v4 = {class.new("square", 2, 2), class.new("strip", 1, 9)}
for i, v in ipairs(v4) do
	print(i, v:describe())
end
local v5 = {a = 1}
local parts = {}
for k, v in pairs(v5) do
	table.insert(parts, k .. "=" .. v)
end
print(table.concat(parts))
local kind = v4[3] and v4[3].kind or "none"
print(kind)
local v6
if #v4 > 1 then
	v6 = "many"
else
	v6 = "few"
end
print(v6)
