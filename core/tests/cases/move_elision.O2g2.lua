local log = {}
local function tap(name, v)
	table.insert(log, name)
	return v
end
local t = {}
local a = tap("a", 1)
local b = tap("b", 2)
local promise = tap("b2", b)
b = tap("a2", a)
a = promise
local x = tap("x", a)
local y = tap("y", b)
t.x = x
t.y = y
print(table.concat(log, ","), a, b, t.x, t.y)
