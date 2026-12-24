local g = 0
local two = {}
local T = {n = 3, list = {4, 1, 7}}
local function two2(a)
	return a, a + 1
end
function T:m(x)
	self.n = 1
	return x - self.n
end
local function f0(x2, y)
	if x2 > 0 then
		local v1 = y
		local v2 = y + 1
		return v1
	end
	return x2
end
local function f4(x3, _)
	return T:m((math.abs(x3)))
end
local a2 = 1
local b = 2
local c = 3
local d = tonumber1
print(d, f4(2, 2))
