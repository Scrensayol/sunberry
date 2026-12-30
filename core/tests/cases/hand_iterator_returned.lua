-- 1 of the 2 functions here have control flow that doesn't fit ifs and loops, and run as numbered steps
return function(value, p1, p2, p3)
	if p3 then
	elseif type(value) ~= "function" then
		local metatable = getmetatable(value)
		if type(metatable) == "table" and metatable.__iter then
			value, p1, p2 = metatable.__iter(value)
		elseif not (type(metatable) == "table" and metatable.__call) then
			if type(value) == "table" then
				value, p1, p2 = nil, value, nil
			else
				for _ in value do
					break
				end
			end
		end
	end
	return value
end
