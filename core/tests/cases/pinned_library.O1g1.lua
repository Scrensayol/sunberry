local v1
v1 = math
local function cubed()
	local v2
	v2 = math.abs(1.0000007)
	return v2 ^ 3
end
print(string.format("%.17g", cubed()))
