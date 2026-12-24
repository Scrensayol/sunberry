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
	local v9 = v3
	local v10
	if type(p8) == "number" then
		local v11 = p8
		v10 = math.abs
		v10 = v10(v11)
	else
		local v12 = p8
		v10 = math.sign
		v10 = v10(v12)
	end
	return v9:m(v10)
end
local v13 = 1
local v14 = 2
local v15 = 3
local v16 = tonumber1
print(v16, f4(f0(3, 2), 2))
