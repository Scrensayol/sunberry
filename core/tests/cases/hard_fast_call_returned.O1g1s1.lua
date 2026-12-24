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
	local v8
	if type(p2) == "number" then
		local v9 = p2
		v8 = math.min
		v8 = v8(v7, v9)
	else
		local v10 = p2
		v8 = math.max
		v8 = v8(v7, v10)
	end
	return v6, v8
end
note(fn3(3, 2, 7))
print(2)
for _, v in v1 do
	print(v)
end
