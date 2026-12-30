local function helper(obj)
	return if obj > 1 then obj + 1 else obj
end
local v1 = {[1] = helper, [2] = helper(1) + helper(2)}
local function depth(p2)
	if type(p2) ~= "table" then
		return 0
	end
	local depth2 = 0
	for _, v in p2 do
		depth2 = math.max(depth2, depth(v))
	end
	return depth2 + 1
end
print(v1[2], depth({1, {2, {3}}}))
