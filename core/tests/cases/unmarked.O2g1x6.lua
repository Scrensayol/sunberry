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
		function typeof(value)
			return "handled " .. tostring(value)
		end
	end
	return v5, typeof
end
local function pairs(p6, p7)
	local v8 = p7
	if p6 then
		local v9 = 8
		local v10 = {
			[1] = function()
				v8 += v9
				v9 += 1
				return v8 + v9
			end
		}
		v8 -= 5
		local v11 = 16
		v10[2] = function()
			v8 += v11
			v11 += 1
			return v8 + v11
		end
		v8 -= 5
		print("counters", v10[1](), v10[2](), v10[1](), v8)
	else
		v8 = tostring(v8)
		print("off", v8)
	end
	return v8
end
local function upval0(p12, p13)
	for i, v in ipairs(p12) do
		if v == p13 then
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
local v15 = function(p14)
	return p14 * 2
end
for i = 1, 3 do
	local v16 = i < 3 and v15 or nil
	local tostring2 = tostring
	local Error = error
	local v17 = tostring2
	local typeof
	local v18
	if v16 then
		v17 = function(...)
			v1[#v1 + 1] = v16
			return tostring2(v16(...))
		end
	end
	typeof = Error
	v18 = #v1
	if v18 > 7 then
		function typeof(value)
			return "handled " .. tostring(value)
		end
	end
	local v19 = v17
	local v20 = typeof
	print(v19(i), pcall(v20, "x" .. i))
end
local print2 = print
local pairs2 = pairs(true, 132)
local v21 = tostring(133)
print("off", v21)
print2(pairs2, v21)
print(upval0({1, 2, 3, 4}, 4), upval0({5, 6}, 5), upval0({}, 1))
