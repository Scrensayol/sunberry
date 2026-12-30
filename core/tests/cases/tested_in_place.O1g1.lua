local v1 = {width = 4, height = 3}
local function sized(p2, p3)
	if not p2 then
		p2 = 4
	end
	p3 = p3 or 3
	return p2 * p3
end
local function drop(p4, player)
	for i = #p4, 1, -1 do
		local v5 = p4[i]
		if player <= v5 then
			print("dropped", v5)
			p4[i] = nil
		else
			break
		end
	end
	return #p4
end
print(sized(), sized(2), sized(nil, 5), drop({
	1,
	2,
	7,
	8,
	9
}, 7))
return {sized, drop}
