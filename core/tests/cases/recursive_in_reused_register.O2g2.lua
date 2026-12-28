local out = {}
local function helper(x)
	return if x > 1 then x + 1 else x
end
out[1] = helper
out[2] = helper(1) + 3
local function depth(t)
	if type(t) ~= "table" then
		return 0
	end
	local most = 0
	for _, v in t do
		most = math.max(most, depth(v))
	end
	return most + 1
end
local v1 = print
local v2 = out[2]
local t = {1, {2, {3}}}
local v3
if type(t) ~= "table" then
	v3 = 0
else
	local most = 0
	for _, v in t do
		most = math.max(most, depth(v))
	end
	v3 = most + 1
end
v1(v2, v3)
