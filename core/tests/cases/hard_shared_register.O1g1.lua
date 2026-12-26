local function f(p1, p2)
	while p1 > 0 do
		if p1 % 2 == 0 then
			local v3 = p2 + p1
			while v3 > 5 do
				v3 -= 3
			end
			print(v3)
		else
			local v4 = tostring(p1)
			while #v4 < 4 do
				v4 ..= "0"
			end
			print(v4)
		end
		p1 -= 1
	end
end
f(4, 6)
local function g(p5, p6, p7)
	local v8 = if p5 > 1 then 0 + p6 * 2 else 0 - p7 * 3
	if p5 > 2 then
		v8 = p6 * 4 + v8
	else
		v8 = p7 * 5 - v8
	end
	if p5 > 3 then
		v8 += #tostring(p6)
		return v8
	end
	return v8 + #{p7}
end
print(g(1, 2, 3), g(3, 2, 3), g(4, 2, 3))
