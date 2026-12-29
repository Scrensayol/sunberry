local function divmod(a, b)
	return a // b, a % b
end
local function remainder(a, b)
	local _, r = divmod(a, b)
	return r
end
local v1 = print
local v2
v2 = 2
local v3 = 2
v1(v2, 1)
