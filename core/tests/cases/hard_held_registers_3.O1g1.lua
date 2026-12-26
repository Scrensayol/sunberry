local v1 = {}
local function advance(p2, p3, p4)
	local v5 = p3
	if p2 then
		v5 = function(...)
			v1[#v1 + 1] = p2
			return p3(p2(...))
		end
	end
	local v6 = p4
	if #v1 > 4 then
		v6 = function(p7)
			return "handled " .. tostring(p7)
		end
	end
	return v5, v6
end
local function counters(p8, p9)
	local v10 = p9
	if p8 then
		local v11 = {}
		for i = 1, 2 do
			local v12 = i * 5
			v11[i] = function()
				v10 += v12
				v12 += 1
				return v10 + v12
			end
			v10 -= 7
		end
		print("counters", v11[1](), v11[2](), v11[1](), v10)
	else
		v10 = tostring(v10)
		print("off", v10)
	end
	return v10
end
local function find(p13, p14)
	for i2, v in ipairs(p13) do
		if v == p14 then
			if not (i2 > 1) then
				break
			end
			return "late", i2
		end
		print("skip", v)
	end
	print("not late")
	return nil
end
local v16 = function(p15)
	return p15 * 3
end
for i3 = 1, 3 do
	local v17, v18 = advance(i3 < 3 and v16 or nil, tostring, error)
	print(v17(i3), pcall(v18, "x" .. i3))
end
print(counters(true, 129), counters(false, 130))
print(find({1, 2, 3, 4}, 4), find({5, 6}, 5), find({}, 1))
