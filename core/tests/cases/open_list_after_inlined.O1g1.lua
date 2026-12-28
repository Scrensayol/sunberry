local v1 = 0
local function bump(p2)
	v1 += p2
	return v1
end
local function items(p3)
	local v4 = {p3 * 2, if rawequal(p3, 0) then 7 else bump(5), math.modf(p3 + 0.5)}
	return v4
end
local v5 = items(3)
print(#v5, v5[1], v5[2], v5[3], v5[4], v1)
