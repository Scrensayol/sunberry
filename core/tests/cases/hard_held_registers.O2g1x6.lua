local v1 = {}
local function l_2(p2, p3, p4)
	local v5 = p3
	if p2 then
		v5 = function(...)
			v1[#v1 + 1] = p2
			return p3(p2(...))
		end
	end
	local v6 = p4
	if #v1 > 5 then
		function v6(p7)
			return "handled " .. tostring(p7)
		end
	end
	return v5, v6
end
local function v15(p8, p9)
	local v10 = p9
	if p8 then
		local v11 = 4
		local v12 = {}
		local v13 = function()
			v10 += v11
			v11 += 1
			return v10 + v11
		end
		local v14
		v12[1] = v13
		v10 -= 7
		v14 = 8
		v12[2] = function()
			v10 += v14
			v14 += 1
			return v10 + v14
		end
		v10 -= 7
		print("counters", v12[1](), v12[2](), v12[1](), v10)
	else
		v10 = tostring(v10)
		print("off", v10)
	end
	return v10
end
local function v18(p16, p17)
	for i, v in ipairs(p16) do
		if v == p17 then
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
local v20 = function(p19)
	return p19 * 4
end
for i = 1, 3 do
	local v21 = i < 3 and v20 or nil
	local tostring2 = tostring
	local Error = error
	local v22 = tostring2
	if v21 then
		v22 = function(...)
			v1[#v1 + 1] = v21
			return tostring2(v21(...))
		end
	end
	local Error2 = Error
	local v23
	if #v1 > 5 then
		function Error2(p24)
			return "handled " .. tostring(p24)
		end
	end
	v23 = v22
	local v25 = Error2
	print(v23(i), pcall(v25, "x" .. i))
end
local print2 = print
local v26 = v15(true, 74)
local v27 = tostring(75)
print("off", v27)
print2(v26, v27)
print(v18({1, 2, 3, 4}, 4), v18({5, 6}, 5), v18({}, 1))
