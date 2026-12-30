local v1 = {}
local function advance(seconds, p2, p3)
	local v4 = p2
	if seconds then
		v4 = function(...)
			v1[#v1 + 1] = seconds
			return p2(seconds(...))
		end
	end
	local v5 = p3
	if #v1 > 4 then
		v5 = function(p6)
			return "handled " .. tostring(p6)
		end
	end
	return v4, v5
end
local function counters(p7, p8)
	local v9 = p8
	if p7 then
		local v10 = {}
		for i = 1, 2 do
			local v11 = i * 5
			v10[i] = function()
				v9 += v11
				v11 += 1
				return v9 + v11
			end
			v9 -= 7
		end
		print("counters", v10[1](), v10[2](), v10[1](), v9)
	else
		v9 = tostring(v9)
		print("off", v9)
	end
	return v9
end
local function find(list, p12)
	for i, v in ipairs(list) do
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
	return p13 * 3
end
for i = 1, 3 do
	local ok, fn = advance(i < 3 and v14 or nil, tostring, error)
	print(ok(i), pcall(fn, "x" .. i))
end
print(counters(true, 129), counters(false, 130))
print(find({1, 2, 3, 4}, 4), find({5, 6}, 5), find({}, 1))
