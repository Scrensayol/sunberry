-- a variable declared before a loop and given a new value every round is still one variable:
-- functions from earlier rounds see the latest value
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
			table.insert(found, now)
		end
	until #found == 0 or round > limit
	return round
end
print(run(5), kept[1](), kept[1](), kept[2]())
local late = {}
for i = 1, 3 do
	local last = nil
	while true do
		last = i * 10
		table.insert(late, function() last += 1 return last end)
		if #late % 2 == 0 then
			break
		end
	end
end
for _, f in late do
	print(f())
end
