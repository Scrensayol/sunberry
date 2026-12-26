local v1 = {}
local function tonumber(p2, p3, p4)
	local v5 = p3
	if p2 then
		v5 = function(...)
			v1[#v1 + 1] = p2
			return p3(p2(...))
		end
	end
	local v6 = p4
	if #v1 > 7 then
		v6 = function(p7)
			return "handled " .. tostring(p7)
		end
	end
	return v5, v6
end
local function v14(p8, p9)
	local v10 = p9
	if p8 then
		local v11 = 4
		local v12 = {
			[1] = function()
				v10 += v11
				v11 += 1
				return v10 + v11
			end
		}
		v10 -= 3
		local v13 = 8
		v12[2] = function()
			v10 += v13
			v13 += 1
			return v10 + v13
		end
		v10 -= 3
		print("counters", v12[1](), v12[2](), v12[1](), v10)
	else
		v10 = tostring(v10)
		print("off", v10)
	end
	return v10
end
local function b(p15, p16)
	for i, v in ipairs(p15) do
		if v == p16 then
			if not (i > 3) then
				break
			end
			return "late", i
		end
		print("skip", v)
	end
	print("not late")
	return nil
end
local function v15(p17)
	return p17 * 2
end
for i2 = 1, 3 do
	local v18 = i2 < 3 and v15 or nil
	local v19
	v19 = tostring
	local v20 = error
	local v21 = v19
	local v22
	if v18 then
		v21 = function(...)
			v1[#v1 + 1] = v18
			return v19(v18(...))
		end
	end
	v22 = v20
	if #v1 > 7 then
		v22 = function(p23)
			return "handled " .. tostring(p23)
		end
	end
	local v24 = v21
	local v25 = v22
	print(v24(i2), pcall(v25, "x" .. i2))
end
local v26 = print
local v27 = v14(true, 20)
local v28
v28 = tostring(21)
print("off", v28)
v26(v27, v28)
print(b({1, 2, 3, 4}, 4), b({5, 6}, 5), b({}, 1))
