local out = {}
local function helper(x)
	if x > 1 then
		return x + 1
	end
	return x
end
out[1] = helper
out[2] = 1 + 3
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
local t2 = {1, {2, {3}}}
local v3
if type(t2) == "table" then
	local most2 = 0
	for _, v4 in t2 do
		most2 = math.max(most2, (depth(v4)))
	end
	v3 = most2 + 1
else
	v3 = 0
end
v1(v2, v3)
