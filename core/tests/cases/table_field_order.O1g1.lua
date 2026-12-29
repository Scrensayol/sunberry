local v1 = {}
local function m(p2, ...)
	v1[#v1 + 1] = p2
	return ...
end
local function keys(p3)
	local v4 = {}
	for v in pairs(p3) do
		v4[#v4 + 1] = tostring(v)
	end
	return table.concat(v4, " ")
end
local v5 = {b = m("b1", 1), a = m("a1", 2)}
v5.b = m("b2", 3)
print(table.concat(v1, ","), v5.a, v5.b, keys(v5))
v1 = {}
local v6 = {a = 1, c = m("c1", 2), b = m("b1", 3), d = 5}
v6.c = m("c2", 4)
print(table.concat(v1, ","), v6.a, v6.b, v6.c, v6.d, keys(v6))
v1 = {}
local v7 = {a = m("a1", 1), b = m("b1", 2)}
v7.a = 3
print(table.concat(v1, ","), v7.a, v7.b, keys(v7))
