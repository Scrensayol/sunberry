local function scaled(p1, p2)
	if p2 == nil then
		p2 = 2
	end
	return p1 * p2
end
local function clampTo(p3, p4)
	if p4 < p3 then
		p3 = p4
	elseif p3 < 0 then
		p3 = 0
	end
	return p3
end
local function report(p5, p6)
	local v7 = p5 .. "=" .. p6
	print(v7, #v7)
	return scaled(p6, #p5)
end
local v8 = 0
for i = 1, 3 do
	local v9 = "round" .. i
	v8 += report(v9, scaled(i))
	if v8 > 40 then
		v8 = 40
	elseif v8 < 0 then
		v8 = 0
	end
end
print(v8, scaled(v8), scaled(v8, 3), clampTo(-1, 5))
