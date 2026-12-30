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
local value = {b = m("b1", 1), a = m("a1", 2)}
value.b = m("b2", 3)
print(table.concat(log, ","), value.a, value.b, keys(value))
log = {}
local value2 = {a = 1, c = m("c1", 2), b = m("b1", 3), d = 5}
value2.c = m("c2", 4)
print(table.concat(log, ","), value2.a, value2.b, value2.c, value2.d, keys(value2))
log = {}
local value3 = {a = m("a1", 1), b = m("b1", 2)}
value3.a = 3
print(table.concat(log, ","), value3.a, value3.b, keys(value3))
