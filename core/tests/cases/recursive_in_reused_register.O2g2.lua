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
local print2 = print
local v1 = out[2]
local t = {1, {2, {3}}}
local most
if type(t) ~= "table" then
	most = 0
else
	local most2 = 0
	for _, v in t do
		most2 = math.max(most2, depth(v))
	end
	most = most2 + 1
end
print2(v1, most)
