local function f0(p1, p2)
	local v3, v4 = two(T:m((if p2 == p1 then p1 else p2) + 1))
	local v5 = v3
	local v6 = v4
	local v7 = v6 % 997
	if not v7 % 2 == 0 then
		if (if v6 % 2 == 0 then -2 else v7) - 8 == v6 then
		end
	end
	if v6 < v6 then
		return 4
	end
	return v6
end
local function f2(sign, abs)
	return sign + abs
end
local function f3(_, _)
end
local function f4(_, p8)
	local v9 = p8
	local v10
	if type(p8) == "number" and type(p8) == "number" then
		local v11 = p8
		local v12 = p8
		v10 = math.max
		v10 = v10(v11, v12)
	else
		local v13 = p8
		local v14 = p8
		v10 = math.min
		v10 = v10(v13, v14)
	end
	return v10
end
local v15 = 1
local v16 = 2
local v17 = 3
local v18 = "4"
local v19 = 31
local v20 = tonumber(v18)
local v21
v21 = v19 % 997
local sign2 = v19 * 3
local v22
local abs2 = f2(v21, 7)
if type(abs2) == "number" then
	local v23 = abs2
	abs2 = math.abs
	abs2 = abs2(v23)
else
	sign2 = math.sign
	sign2 = sign2(abs2)
	v20 = v22 + sign2
	local v24 = v20 % 997
	v20 = warn
	sign2 = f01
	abs2 = f1
	abs2 = abs2(2)
end
v20(f2(sign2, abs2), 10)
