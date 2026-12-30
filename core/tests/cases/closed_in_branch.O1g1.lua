local count = 0
local function bump()
	count += 1
	for _ = 1, 1 do
		return count
	end
end
if __rosetta then
	return
end
local v1 = function()
	print(bump(), bump())
end
local v2 = v1()
