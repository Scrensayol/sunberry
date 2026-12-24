local v1 = 0
local v2 = {}
local v3 = {n = 3, list = {4, 1, 7}}
local function two(p4)
	return p4, p4 + 1
end
function v3:m(p5)
	self.n = 1
	return p5 - self.n
end
local function f0(p6, p7)
	if p6 > 0 then
		return (two(p7))
	end
	return p6
end
local function f4(p8, _)
	return v3:m(math.abs(p8))
end
local v9 = 1
local v10 = 2
local v11 = 3
local v12 = tonumber1
print(v12, f4(f0(3, 2), 2))
