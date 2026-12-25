local kept = {}
local function run(limit)
	local round = 0
	local found = {}
	repeat
		round += 1
		found = {}
		local now = round
		table.insert(kept, function()
			table.insert(found, now)
			return #found
		end)
		if now ~= 2 then
			local v1 = found
			table.insert(v1, now)
		end
	until #found == 0 or limit < round
	return round
end
print(run(5), kept[1](), kept[1](), kept[2]())
local late = {}
for i = 1, 3 do
	local last
	repeat
		last = i * 10
		table.insert(late, function()
			last += 1
			return last
		end)
	until #late % 2 == 0
end
for _, f in late do
	print(f())
end
