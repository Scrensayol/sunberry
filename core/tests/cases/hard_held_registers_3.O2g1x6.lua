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
local function v20(p9, p10)
	local v11 = p10
	if p9 then
		local v12 = {}
		local v13 = 5
		local v14 = function()
			v11 += v13
			v13 += 1
			return v11 + v13
		end
		v12[1] = v14
		v11 -= 7
		local v15 = 10
		local v16 = function()
			v11 += v15
			v15 += 1
			return v11 + v15
		end
		v12[2] = v16
		v11 -= 7
		local print2 = print
		print2("counters", v12[1](), v12[2](), v12[1](), v11)
	else
		local v17 = v11
		local v18 = tostring(v17)
		v11 = v18
		local print2 = print
		local v19 = v11
		print2("off", v19)
	end
	return v11
end
local function getmetatable(p21, p22)
	for i, v in ipairs(p21) do
		if v == p22 then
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
local function v24(p23)
	return p23 * 3
end
for i = 1, 3 do
	local v25
	local v26
	local v27
	local v28
	local v29 = i < 3
	if v29 then
		v25 = v24
		v29 = v25
	end
	local v30 = not v29
	if not v30 then
		v26 = tostring
		v27 = error
		v28 = v26
		local v31 = v25
		if v31 then
			function v28(...)
				v1[#v1 + 1] = v25
				return v26(v25(...))
			end
			v31 = false
		end
		v30 = v31
	end
	if v30 then
		local tostring2 = tostring
		v27 = error
		v28 = tostring2
	end
	local v32 = v27
	if #v1 > 4 then
		v32 = function(p33)
			return "handled " .. tostring(p33)
		end
	end
	local v34 = v28
	local v35 = v32
	print(v34(i), pcall(v35, "x" .. i))
end
local print2 = print
local functionResult = v20(true, 129)
local v36 = tostring(130)
print("off", v36)
print2(functionResult, v36)
print(getmetatable({1, 2, 3, 4}, 4), getmetatable({5, 6}, 5), getmetatable({}, 1))
