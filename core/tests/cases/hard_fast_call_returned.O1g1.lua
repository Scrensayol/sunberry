local v1 = {}
local function note(...)
	v1[#v1 + 1] = table.concat({...})
	return ...
end
local function fn3(_, _, p2)
	local v3
	v3 = v3 or math.max(2) * 3
	return 1, math.min(8, p2)
end
note(fn3(3, 2, 7))
print(2)
for _, v in v1 do
	print(v)
end
