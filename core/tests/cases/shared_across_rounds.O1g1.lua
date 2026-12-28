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
			table.insert(v4, v5)
		end
	until #v4 == 0 or p2 < v3
	return v3
end
print(run(5), v1[1](), v1[1](), v1[2]())
local v6 = {}
for i = 1, 3 do
	local v7
	repeat
		v7 = i * 10
		table.insert(v6, function()
			v7 += 1
			return v7
		end)
	until #v6 % 2 == 0
end
for _, v in v6 do
	print(v())
end
