local function helper(p1)
	if p1 > 1 then
		return p1 + 1
	end
	return p1
end
local v2 = {[1] = helper, [2] = helper(1) + helper(2)}
local function depth(p3)
	if type(p3) ~= "table" then
		return 0
	end
	local v4 = 0
	for _, v in p3 do
		v4 = math.max(v4, depth(v))
	end
	return v4 + 1
end
print(v2[2], depth({1, {2, {3}}}))
