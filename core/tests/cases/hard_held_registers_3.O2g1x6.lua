local v1 = {}
local function rawget(p2, p3, p4)
	local v5 = p3
	if p2 then
		function v5(...)
			v1[#v1 + 1] = p2
			return p3(p2(...))
		end
	end
	local v6 = p4
	if #v1 > 4 then
		local v8 = function(p7)
			return "handled " .. tostring(p7)
		end
		return v5, v8
	end
	return v5, v6
end
local function v18(p9, p10)
	local v11 = p10
	if p9 then
		local v12 = {}
		local v13 = 5
		local value = function()
			v11 += v13
			v13 += 1
			return v11 + v13
		end
		v12[1] = value
		v11 -= 7
		local v14 = 10
		local value2 = function()
			v11 += v14
			v14 += 1
			return v11 + v14
		end
		v12[2] = value2
		v11 -= 7
		local print2 = print
		print2("counters", v12[1](), v12[2](), v12[1](), v11)
	else
		local v15 = v11
		local v16 = tostring(v15)
		v11 = v16
		local print2 = print
		local v17 = v11
		print2("off", v17)
	end
	return v11
end
local function getmetatable(list, p19)
	for i, v in ipairs(list) do
		if v == p19 then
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
local function v21(p20)
	return p20 * 3
end
for i = 1, 3 do
	local v22
	local v23
	local v24
	local v25
	local v26 = i < 3
	if v26 then
		v22 = v21
		v26 = v22
	end
	local v27 = not v26
	if not v27 then
		v23 = tostring
		v24 = error
		v25 = v23
		local v28 = v22
		if v28 then
			function v25(...)
				v1[#v1 + 1] = v22
				return v23(v22(...))
			end
			v28 = false
		end
		v27 = v28
	end
	if v27 then
		local tostring2 = tostring
		v24 = error
		v25 = tostring2
	end
	local v29 = v24
	if #v1 > 4 then
		v29 = function(p30)
			return "handled " .. tostring(p30)
		end
	end
	local v31 = v25
	local v32 = v29
	print(v31(i), pcall(v32, "x" .. i))
end
local print2 = print
local functionResult = v18(true, 129)
local value = tostring(130)
print("off", value)
print2(functionResult, value)
print(getmetatable({1, 2, 3, 4}, 4), getmetatable({5, 6}, 5), getmetatable({}, 1))
