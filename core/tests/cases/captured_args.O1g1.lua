local v1 = 1
local function bump()
	v1 += 10
	return v1
end
local max = math.max
local v2 = {}
function v2:show(...)
	return select("#", ...), ...
end
print(v1, bump(), v1)
print(math.max(v1, bump()), v1)
print(max(v1, bump()), v1)
print(v2:show(v1, bump(), v1))
print(tostring(v1) .. tostring(bump()), v1)
local v3 = {v1, bump(), v1}
print(v3[1], v3[2], v3[3])
print(v1 + bump(), v1)
local v4, v5 = print, select
local v6
v6 = 2
local v7 = v1
v4(v5(v6, v7, bump(), v1))
