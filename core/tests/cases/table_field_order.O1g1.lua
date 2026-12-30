local v1 = {}
local function m(value, ...)
	v1[#v1 + 1] = value
	return ...
end
local function keys(t)
	local parts = {}
	for v in pairs(t) do
		parts[#parts + 1] = tostring(v)
	end
	return table.concat(parts, " ")
end
local value = {b = m("b1", 1), a = m("a1", 2)}
value.b = m("b2", 3)
print(table.concat(v1, ","), value.a, value.b, keys(value))
v1 = {}
local value2 = {a = 1, c = m("c1", 2), b = m("b1", 3), d = 5}
value2.c = m("c2", 4)
print(table.concat(v1, ","), value2.a, value2.b, value2.c, value2.d, keys(value2))
v1 = {}
local value3 = {a = m("a1", 1), b = m("b1", 2)}
value3.a = 3
print(table.concat(v1, ","), value3.a, value3.b, keys(value3))
