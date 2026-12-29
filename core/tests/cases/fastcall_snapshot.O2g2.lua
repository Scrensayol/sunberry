local x = 7
local function bump()
	x = 42
	return -100
end
local function id(v)
	return v
end
local v1 = print
local v2 = x
v1(math.max(v2, bump()), x)
x = 7
local v3 = print
local v4 = x
v3(math.clamp(v4, bump(), 10), x)
