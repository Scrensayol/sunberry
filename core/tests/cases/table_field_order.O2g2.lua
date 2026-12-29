local log = {}
local function m(tag, ...)
	log[#log + 1] = tag
	return ...
end
local function keys(t)
	local out = {}
	for k in pairs(t) do
		out[#out + 1] = tostring(k)
	end
	return table.concat(out, " ")
end
local v1 = {b = m("b1", 1), a = m("a1", 2)}
v1.b = m("b2", 3)
print(table.concat(log, ","), v1.a, v1.b, keys(v1))
log = {}
local v2 = {a = 1, c = m("c1", 2), b = m("b1", 3), d = 5}
v2.c = m("c2", 4)
print(table.concat(log, ","), v2.a, v2.b, v2.c, v2.d, keys(v2))
log = {}
local v3 = {a = m("a1", 1), b = m("b1", 2)}
v3.a = 3
print(table.concat(log, ","), v3.a, v3.b, keys(v3))
