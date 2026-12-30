local v1 = {}
local function advance(seconds, p2, text)
	local v3 = p2
	if seconds then
		v3 = function(...)
			v1[#v1 + 1] = seconds
			return p2(seconds(...))
		end
	end
	local v4 = text
	if #v1 > 7 then
		v4 = function(p5)
			return "handled " .. tostring(p5)
		end
	end
	return v3, v4
end
local function counters(p6, p7)
	local v8 = p7
	if p6 then
		local v9 = {}
		for i = 1, 2 do
			local v10 = i * 8
			v9[i] = function()
				v8 += v10
				v10 += 1
				return v8 + v10
			end
			v8 -= 5
		end
		print("counters", v9[1](), v9[2](), v9[1](), v8)
	else
		v8 = tostring(v8)
		print("off", v8)
	end
	return v8
end
local function find(p11, p12)
	for i, v in ipairs(p11) do
		if v == p12 then
			if not (i > 1) then
				break
			end
			return "late", i
		end
		print("skip", v)
	end
	print("not late")
	return nil
end
local v14 = function(p13)
	return p13 * 2
end
for i = 1, 3 do
	local v15, v16 = advance(i < 3 and v14 or nil, tostring, error)
	print(v15(i), pcall(v16, "x" .. i))
end
print(counters(true, 132), counters(false, 133))
print(find({1, 2, 3, 4}, 4), find({5, 6}, 5), find({}, 1))
