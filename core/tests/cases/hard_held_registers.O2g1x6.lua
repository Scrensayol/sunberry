local v1 = {}
local function l_2(p2, Use, p3)
	local v4 = Use
	if p2 then
		v4 = function(...)
			v1[#v1 + 1] = p2
			return Use(p2(...))
		end
	end
	local v5 = p3
	if #v1 > 5 then
		function v5(p6)
			return "handled " .. tostring(p6)
		end
	end
	return v4, v5
end
local function v13(p7, p8)
	local v9 = p8
	if p7 then
		local v10 = 4
		local v11 = {}
		local value = function()
			v9 += v10
			v10 += 1
			return v9 + v10
		end
		local v12
		v11[1] = value
		v9 -= 7
		v12 = 8
		v11[2] = function()
			v9 += v12
			v12 += 1
			return v9 + v12
		end
		v9 -= 7
		print("counters", v11[1](), v11[2](), v11[1](), v9)
	else
		v9 = tostring(v9)
		print("off", v9)
	end
	return v9
end
local function v15(list, p14)
	for i, v in ipairs(list) do
		if v == p14 then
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
local v17 = function(p16)
	return p16 * 4
end
for i = 1, 3 do
	local v18 = i < 3 and v17 or nil
	local tostring2 = tostring
	local Error = error
	local v19 = tostring2
	if v18 then
		v19 = function(...)
			v1[#v1 + 1] = v18
			return tostring2(v18(...))
		end
	end
	local v20 = Error
	local v21
	if #v1 > 5 then
		function v20(p22)
			return "handled " .. tostring(p22)
		end
	end
	v21 = v19
	local v23 = v20
	print(v21(i), pcall(v23, "x" .. i))
end
local print2 = print
local v24 = v13(true, 74)
local value = tostring(75)
print("off", value)
print2(v24, value)
print(v15({1, 2, 3, 4}, 4), v15({5, 6}, 5), v15({}, 1))
