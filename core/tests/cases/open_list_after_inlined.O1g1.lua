local count = 0
local function bump(p1)
	count += p1
	return count
end
local function items(p2)
	local v3 = {p2 * 2, if rawequal(p2, 0) then 7 else bump(5), math.modf(p2 + 0.5)}
	return v3
end
local items2 = items(3)
print(#items2, items2[1], items2[2], items2[3], items2[4], count)
