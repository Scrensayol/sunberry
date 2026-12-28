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
print(math.max(n, bump()), n)
print(max(n, bump()), n)
print(obj:show(n, bump(), n))
print(tostring(n) .. tostring(bump()), n)
local t = {n, bump(), n}
print(t[1], t[2], t[3])
print(n + bump(), n)
local v1 = print
local v2 = select
local v3
v3 = 2
local v4 = n
v1(v2(v3, v4, bump(), n))
