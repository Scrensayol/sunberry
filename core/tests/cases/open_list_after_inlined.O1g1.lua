local v1 = 0
local function bump(p2)
	v1 += p2
	return v1
end
local function items(p3)
	return {p3 * 2, if rawequal(p3, 0) then 7 else bump(5), math.modf(p3 + 0.5)}
end
local v4 = items(3)
print(#v4, v4[1], v4[2], v4[3], v4[4], v1)
