-- duplicate fields keep the order their stores ran, and a template's constant fields
-- stay where the template has them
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
local a = { b = m("b1", 1), a = m("a1", 2), b = m("b2", 3) }
print(table.concat(log, ","), a.a, a.b, keys(a))
log = {}
local b = { a = 1, c = m("c1", 2), b = m("b1", 3), c = m("c2", 4), d = 5 }
print(table.concat(log, ","), b.a, b.b, b.c, b.d, keys(b))
log = {}
local c = { a = m("a1", 1), b = m("b1", 2), a = 3 }
print(table.concat(log, ","), c.a, c.b, keys(c))
