local function helper(obj)
	return if obj > 1 then obj + 1 else obj
end
local v1 = {[1] = helper, [2] = helper(1) + helper(2)}
local function depth(list)
	if type(list) ~= "table" then
		return 0
	end
	local v2 = 0
	for _, v in list do
		v2 = math.max(v2, depth(v))
	end
	return v2 + 1
end
print(v1[2], depth({1, {2, {3}}}))
