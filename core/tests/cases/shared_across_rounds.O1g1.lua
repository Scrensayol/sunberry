local v1 = {}
local function run(p2)
	local count = 0
	local v3 = {}
	repeat
		count += 1
		v3 = {}
		local v4 = count
		table.insert(v1, function()
			table.insert(v3, v4)
			return #v3
		end)
		if v4 ~= 2 then
			table.insert(v3, v4)
		end
	until #v3 == 0 or p2 < count
	return count
end
print(run(5), v1[1](), v1[1](), v1[2]())
local v5 = {}
for i = 1, 3 do
	local v6
	repeat
		v6 = i * 10
		table.insert(v5, function()
			v6 += 1
			return v6
		end)
	until #v5 % 2 == 0
end
for _, v in v5 do
	print(v())
end
