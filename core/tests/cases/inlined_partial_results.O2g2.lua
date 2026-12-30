local function divmod(a, b)
	return a // b, a % b
end
local function remainder(a, b)
	local _, r = divmod(a, b)
	return r
end
local print2 = print
local v1
v1 = 2
local v2 = 2
print2(v1, 1)
