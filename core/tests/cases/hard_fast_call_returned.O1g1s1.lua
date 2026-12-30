local v1 = {}
local function note(...)
	v1[#v1 + 1] = table.concat({...})
	return ...
end
local function fn3(_, _, p2)
	local v3
	local v4 = v3
	if not v4 then
		local v5 = 2
		v4 = math.min(v5) * 3
	end
	local v6 = v4
	local v7 = 1
	local v8
	v8 = 8
	local max
	if type(p2) == "number" then
		local v9 = p2
		max = math.min
		max = max(v8, v9)
	else
		local v10 = p2
		max = math.max
		max = max(v8, v10)
	end
	return v7, max
end
note(fn3(3, 2, 7))
print(2)
for _, v in v1 do
	print(v)
end
