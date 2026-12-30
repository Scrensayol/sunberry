-- `x = x or y` works on a copy of x: tested where it is, it was an `if`. And a loop's last `continue`
-- is the jump over an `else` that leaves the loop
local limits = { width = 4, height = 3 }
local function sized(width, height)
	if not width then
		width = limits.width
	end
	height = height or limits.height
	return width * height
end
local function drop(list, below)
	for i = #list, 1, -1 do
		local item = list[i]
		if item >= below then
			print("dropped", item)
			list[i] = nil
		else
			break
		end
	end
	return #list
end
print(sized(), sized(2), sized(nil, 5), drop({ 1, 2, 7, 8, 9 }, 7))
return { sized, drop }
