-- 1 of the 2 functions here have control flow that doesn't fit ifs and loops, and run as numbered steps
return function(p1, p2, p3, p4)
	local v5, v6
	local v7
	if p4 then
		v7 = 1
	else
		if type(p2) ~= "function" then
			local v8 = getmetatable(p2)
			if type(v8) == "table" and v8.__iter then
				p2, p3, p4 = v8.__iter(p2)
			elseif not (type(v8) == "table" and v8.__call) then
				if type(p2) == "table" then
					p2, p3, p4 = nil, p2, nil
				else
					for _ in p2 do
						break
					end
				end
			end
		end
		v7 = 2
	end
	while true do
		if v7 < 2 then
			v7 = 2
		else
			p4, v5 = (if p1 == nil then next else p1)(p2, p3)
			if p4 ~= nil then
				p3 = p4
				v7 = 1
			else
				return
			end
		end
	end
end
