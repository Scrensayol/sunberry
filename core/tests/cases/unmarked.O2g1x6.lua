local v1 = {}
local function x(p2, p3, p4)
	local v5 = p3
	if p2 then
		v5 = function(...)
			v1[#v1 + 1] = p2
			return p3(p2(...))
		end
	end
	local typeof = p4
	if #v1 > 7 then
		function typeof(p6)
			return "handled " .. tostring(p6)
		end
	end
	return v5, typeof
end
local function pairs(p7, p8)
	local v9 = p8
	if p7 then
		local v10 = 8
		local v11 = {
			[1] = function()
				v9 += v10
				v10 += 1
				return v9 + v10
			end
		}
		v9 -= 5
		local v12 = 16
		v11[2] = function()
			v9 += v12
			v12 += 1
			return v9 + v12
		end
		v9 -= 5
		print("counters", v11[1](), v11[2](), v11[1](), v9)
	else
		v9 = tostring(v9)
		print("off", v9)
	end
	return v9
end
local function upval0(p13, p14)
	for i, v in ipairs(p13) do
		if v == p14 then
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
local v16 = function(p15)
	return p15 * 2
end
for i2 = 1, 3 do
	local v17 = i2 < 3 and v16 or nil
	local v18
	v18 = tostring
	local v19 = error
	local v20 = v18
	local typeof2
	local v21
	if v17 then
		v20 = function(...)
			v1[#v1 + 1] = v17
			return v18(v17(...))
		end
	end
	typeof2 = v19
	v21 = #v1
	if v21 > 7 then
		function typeof2(p22)
			return "handled " .. tostring(p22)
		end
	end
	local v23 = v20
	local v24 = typeof2
	print(v23(i2), pcall(v24, "x" .. i2))
end
local v25 = print
local v26 = pairs(true, 132)
local v27
v27 = tostring(133)
print("off", v27)
v25(v26, v27)
print(upval0({1, 2, 3, 4}, 4), upval0({5, 6}, 5), upval0({}, 1))
