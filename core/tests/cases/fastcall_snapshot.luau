-- a fast call can read a captured local after evaluating a later argument; a
-- copied snapshot from a call that was inlined there has to stay a copy
local x = 7
local function bump()
	x = 42
	return -100
end
local function id(v)
	return v
end
print(math.max(id(x), bump()), x)
x = 7
print(math.clamp(id(x), bump(), 10), x)
