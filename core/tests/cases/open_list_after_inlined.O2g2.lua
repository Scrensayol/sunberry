local count = 0
local function bump(by)
	count += by
	return count
end
local function items(a)
	local t = {a * 2, if rawequal(a, 0) then 7 else bump(5), math.modf(a + 0.5)}
	return t
end
local t = items(3)
print(#t, t[1], t[2], t[3], t[4], count)
