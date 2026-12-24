local v1 = {}
local function note(...)
	v1[#v1 + 1] = table.concat({...})
	return ...
end
local function fn3(_, _, p2)
	local v3
	if not v3 then
		local v4 = 2
		v3 = math.min(v4) * 3
	end
	local v5 = v3
	local v6 = 1
	local v7
	v7 = 8
	local min
	if type(p2) == "number" then
		local v8 = p2
		min = math.min
		min = min(v7, v8)
	else
		local v9 = p2
		min = math.max
		min = min(v7, v9)
	end
	return v6, min
end
note(fn3(3, 2, 7))
print(2)
for _, v in v1 do
	print(v)
end
