local v1 = {}
local function note(...)
	v1[#v1 + 1] = table.concat({...})
	return ...
end
local function fn0(p2, p3, p4)
	if p2 and p4 >= 6 then
		if (p4 == p3 and p4 or p4) < p2 then
			local function f26(p5)
				return p3 + p5
			end
		elseif p3 == 1 then
			local function f27(p6)
				p3 %= 1009
				return p3 + p6
			end
			local v7 = note
			local v8 = p3
			p3 %= 1009
			v7(p3 + v8, p3)
		end
	else
		local v9 = p4
		p4 = p3
		p3 = v9
	end
	return p2, p3, p4
end
note(fn0(1, 5, 8))
