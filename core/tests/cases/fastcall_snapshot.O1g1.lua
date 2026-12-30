local v1 = 7
local function bump()
	v1 = 42
	return -100
end
local function id(value)
	return value
end
print(math.max(id(v1), bump()), v1)
v1 = 7
print(math.clamp(id(v1), bump(), 10), v1)
