local v1 = {}
local function tap(p2, p3)
	table.insert(v1, p2)
	return p3
end
local v4 = {}
local v5, v6 = tap("a", 1), tap("b", 2)
local v7 = tap("b2", v6)
local v8 = tap("a2", v5)
local v9 = v7
local v10 = tap("x", v9)
local v11 = tap("y", v8)
v4.x = v10
v4.y = v11
print(table.concat(v1, ","), v9, v8, v4.x, v4.y)
