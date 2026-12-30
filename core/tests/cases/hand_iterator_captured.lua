-- 1 of the 3 functions here have control flow that doesn't fit ifs and loops, and run as numbered steps
return function(p1, p2, p3, p4)
	local v5 = {p1}
	local v6, v7
	local v8
	do
		local v9 = v5
		function v7()
			return v9[1]
		end
	end
	if p4 then
		v8 = 1
	else
		if type(v5[1]) ~= "function" then
			local metatable = getmetatable(v5[1])
			if type(metatable) == "table" and metatable.__iter then
				v5[1], p2, p3 = metatable.__iter(v5[1])
			elseif not (type(metatable) == "table" and metatable.__call) then
				if type(v5[1]) == "table" then
					v5[1], p2, p3 = nil, v5[1], nil
				else
					for _ in v5[1] do
						break
					end
				end
			end
		end
		v8 = 2
	end
	while true do
		if v8 < 2 then
			v8 = 2
		else
			p4, v6 = (if v5[1] == nil then next else v5[1])(p2, p3)
			if p4 ~= nil then
				p3 = p4
				v8 = 1
			else
				return v7
			end
		end
	end
end
