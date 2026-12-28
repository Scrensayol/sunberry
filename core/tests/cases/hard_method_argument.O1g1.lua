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
	return if p6 > 0 then two(p7) else p6
end
local function f4(p8, _)
	return v3:m(math.abs(p8))
end
local v9, v10, v11, v12 = 1, 2, 3, tonumber1
print(v12, f4(f0(3, 2), 2))
