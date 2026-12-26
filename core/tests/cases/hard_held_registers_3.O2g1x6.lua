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
local function v22(p9, p10)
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
		local v17 = print
		v17("counters", v12[1](), v12[2](), v12[1](), v11)
	else
		local v18 = v11
		local v19 = tostring(v18)
		v11 = v19
		local v20 = print
		local v21 = v11
		v20("off", v21)
	end
	return v11
end
local function getmetatable(p23, p24)
	for i, v in ipairs(p23) do
		if v == p24 then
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
local function v26(p25)
	return p25 * 3
end
for i2 = 1, 3 do
	local v27
	local v28
	local v29
	local v30
	local v31 = i2 < 3
	if v31 then
		v27 = v26
		v31 = v27
	end
	local v32 = not v31
	if not v32 then
		v28 = tostring
		v29 = error
		v30 = v28
		local v33 = v27
		if v33 then
			function v30(...)
				v1[#v1 + 1] = v27
				return v28(v27(...))
			end
			v33 = false
		end
		v32 = v33
	end
	if v32 then
		local v34 = tostring
		v29 = error
		v30 = v34
	end
	local v35 = v29
	if #v1 > 4 then
		v35 = function(p36)
			return "handled " .. tostring(p36)
		end
	end
	local v37 = v30
	local v38 = v35
	print(v37(i2), pcall(v38, "x" .. i2))
end
local v39 = print
local v40 = v22(true, 129)
local v41
v41 = tostring(130)
print("off", v41)
v39(v40, v41)
print(getmetatable({1, 2, 3, 4}, 4), getmetatable({5, 6}, 5), getmetatable({}, 1))
