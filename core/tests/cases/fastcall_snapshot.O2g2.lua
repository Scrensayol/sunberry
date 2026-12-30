local x = 7
local function bump()
	x = 42
	return -100
end
local function id(v)
	return v
end
local print2 = print
local v1 = x
print2(math.max(v1, bump()), x)
x = 7
local print3 = print
local v2 = x
print3(math.clamp(v2, bump(), 10), x)
