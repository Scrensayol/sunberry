local function scaled(p1, k)
	if k == nil then
		k = 2
	end
	return p1 * k
end
local function clampTo(p2, p3)
	if p3 < p2 then
		p2 = p3
	elseif p2 < 0 then
		p2 = 0
	end
	return p2
end
local function report(p4, p5)
	local v6 = p4 .. "=" .. p5
	print(v6, #v6)
	return scaled(p5, #p4)
end
local v7 = 0
for i = 1, 3 do
	local v8 = "round" .. i
	v7 += report(v8, scaled(i))
	if v7 > 40 then
		v7 = 40
	elseif v7 < 0 then
		v7 = 0
	end
end
print(v7, scaled(v7), scaled(v7, 3), clampTo(-1, 5))
