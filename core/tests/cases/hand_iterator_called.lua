-- 1 of the 2 functions here have control flow that doesn't fit ifs and loops, and run as numbered steps
return function(p1, list, p2, p3)
	local v4, v5
	local v6
	if p3 then
		v6 = 1
	else
		if type(list) ~= "function" then
			local metatable = getmetatable(list)
			if type(metatable) == "table" and metatable.__iter then
				list, p2, p3 = metatable.__iter(list)
			elseif not (type(metatable) == "table" and metatable.__call) then
				if type(list) == "table" then
					list, p2, p3 = nil, list, nil
				else
					for _ in list do
						break
					end
				end
			end
		end
		v6 = 2
	end
	while true do
		if v6 < 2 then
			v6 = 2
		else
			p3, v4 = (if p1 == nil then next else p1)(list, p2)
			if p3 ~= nil then
				p2 = p3
				v6 = 1
			else
				return
			end
		end
	end
end
