local G = 0
local log = {}
local function note(...)
	log[#log + 1] = table.concat({...})
	return ...
end
local function fn3(_, _, c)
	local v59
	v59 = v59 or 6
	return 1, (math.min(8, c))
end
note(fn3(3, 2, 7))
print(2)
for _, v in log do
	print(v)
end
