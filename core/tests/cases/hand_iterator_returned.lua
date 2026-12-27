-- 1 of the 2 functions here have control flow that doesn't fit ifs and loops, and run as numbered steps
return function(p1, p2, p3, p4)
	if p4 then
	elseif type(p1) ~= "function" then
		local v5 = getmetatable(p1)
		if type(v5) == "table" and v5.__iter then
			p1, p2, p3 = v5.__iter(p1)
		elseif not (type(v5) == "table" and v5.__call) then
			if type(p1) == "table" then
				p1, p2, p3 = nil, p1, nil
			else
				for _ in p1 do
					break
				end
			end
		end
	end
	return p1
end
