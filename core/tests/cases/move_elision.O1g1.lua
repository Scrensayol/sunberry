local v1 = {}
local function tap(p2, tapHandler)
	table.insert(v1, p2)
	return tapHandler
end
local v3 = {}
local promise, promise2 = tap("a", 1), tap("b", 2)
local promise3 = tap("b2", promise2)
local promise4 = tap("a2", promise)
local promise5 = promise3
local x = tap("x", promise5)
local y = tap("y", promise4)
v3.x = x
v3.y = y
print(table.concat(v1, ","), promise5, promise4, v3.x, v3.y)
