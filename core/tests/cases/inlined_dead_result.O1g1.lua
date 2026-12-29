local v1 = {count = 0}
local function bump(p2)
	v1.count += p2
	return v1.count
end
local function bumpTwice(p3)
	bump(p3)
	return bump(p3)
end
print(bumpTwice(2), v1.count)
