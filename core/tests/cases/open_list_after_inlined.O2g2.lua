local count = 0
local function bump(by)
	count += by
	return count
end
local function items(a)
	local t = {a * 2, if rawequal(a, 0) then 7 else bump(5), math.modf(a + 0.5)}
	return t
end
local v1 = {}
local v2 = 6
local v3
if rawequal(3, 0) then
	v3 = 7
else
	bump(5)
	v3 = count
end
v1 = {v2, v3, math.modf(3.5)}
print(#v1, v1[1], v1[2], v1[3], v1[4], count)
