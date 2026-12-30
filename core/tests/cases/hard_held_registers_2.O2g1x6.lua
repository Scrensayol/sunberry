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
local function b(list, p15)
	for i, v in ipairs(list) do
		if v == p15 then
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
local function v12(p16)
	return p16 * 2
end
for i = 1, 3 do
	local v17 = i < 3 and v12 or nil
	local tostring2 = tostring
	local Error = error
	local v18 = tostring2
	local err
	if v17 then
		v18 = function(...)
			v1[#v1 + 1] = v17
			return tostring2(v17(...))
		end
	end
	err = Error
	if #v1 > 7 then
		err = function(p19)
			return "handled " .. tostring(p19)
		end
	end
	local v20 = v18
	local v21 = err
	print(v20(i), pcall(v21, "x" .. i))
end
local print2 = print
local localResult = v14(true, 20)
local value = tostring(21)
print("off", value)
print2(localResult, value)
print(b({1, 2, 3, 4}, 4), b({5, 6}, 5), b({}, 1))
