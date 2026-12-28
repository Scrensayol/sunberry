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
	local v8 = 0
	if p5 > 1 then
		local v9 = p6 * 2
		v8 += v9
	else
		local v10 = p7 * 3
		v8 -= v10
	end
	if p5 > 2 then
		local v11 = p6 * 4
		v11 += v8
		v8 = v11
	else
		local v12 = p7 * 5
		v12 -= v8
		v8 = v12
	end
	if p5 > 3 then
		local v13 = tostring(p6)
		v8 += #v13
	else
		local v14 = {p7}
		v8 += #v14
	end
	return v8
end
print(g(1, 2, 3), g(3, 2, 3), g(4, 2, 3))
