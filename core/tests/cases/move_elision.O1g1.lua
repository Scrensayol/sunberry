local parts = {}
local function tap(p1, tapCallback)
	table.insert(parts, p1)
	return tapCallback
end
local v2 = {}
local tapCallback, tapCallback2 = tap("a", 1), tap("b", 2)
local v3 = tap("b2", tapCallback2)
local tapCallback3 = tap("a2", tapCallback)
local v4 = v3
local x = tap("x", v4)
local y = tap("y", tapCallback3)
v2.x = x
v2.y = y
print(table.concat(parts, ","), v4, tapCallback3, v2.x, v2.y)
