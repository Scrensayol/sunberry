local v1 = {}
local function run(p2)
	local v3 = 0
	local v4 = {}
	repeat
		v3 += 1
		v4 = {}
		local v5 = v3
		table.insert(v1, function()
			table.insert(v4, v5)
			return #v4
		end)
		if v5 ~= 2 then
			local v6 = v4
			table.insert(v6, v5)
		end
	until #v4 == 0 or p2 < v3
	return v3
end
print(run(5), v1[1](), v1[1](), v1[2]())
local v7 = {}
for i = 1, 3 do
	local v8
	repeat
		v8 = i * 10
		table.insert(v7, function()
			v8 += 1
			return v8
		end)
	until #v7 % 2 == 0
end
for _, v in v7 do
	print(v())
end
