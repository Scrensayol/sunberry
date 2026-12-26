local function pairs(p1, p2)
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
pairs(4, 6)
local function b(p5, p6, p7)
	local v8 = if p5 > 1 then 0 + p6 * 2 else 0 - p7 * 3
	local v9
	if p5 > 2 then
		v9 = p6 * 4 + v8
	else
		v9 = p7 * 5 - v8
	end
	return v9 + #(if p5 > 3 then tostring(p6) else {p7})
end
print(b(1, 2, 3), b(3, 2, 3), b(4, 2, 3))
