local v1 = 0
local function bump(p2)
	v1 += p2
	return v1
end
local function items(p3)
	local v4 = {p3 * 2, if rawequal(p3, 0) then 7 else bump(5), math.modf(p3 + 0.5)}
	return v4
end
local itemsResult = items(3)
print(#itemsResult, itemsResult[1], itemsResult[2], itemsResult[3], itemsResult[4], v1)
