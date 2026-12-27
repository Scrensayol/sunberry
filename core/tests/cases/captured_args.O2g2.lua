local n = 1
local function bump()
	n += 10
	return n
end
local max = math.max
local obj = {}
function obj:show(...)
	return select("#", ...), ...
end
print(n, bump(), n)
local v1 = print
local v2 = bump()
local v3 = n
v1(math.max(v3, v2), n)
print(max(n, bump()), n)
print(obj:show(n, bump(), n))
print(tostring(n) .. tostring(bump()), n)
local t = {n, bump(), n}
print(t[1], t[2], t[3])
print(n + bump(), n)
local v4 = print
local v5 = select
local v6
v6 = 2
local v7 = n
v4(v5(v6, v7, bump(), n))
