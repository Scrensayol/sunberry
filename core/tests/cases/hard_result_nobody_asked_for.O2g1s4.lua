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
	local max
	if type(p8) == "number" and type(p8) == "number" then
		local v10 = p8
		local v11 = p8
		max = math.max
		max = max(v10, v11)
	else
		local v12 = p8
		local v13 = p8
		max = math.min
		max = max(v12, v13)
	end
	return max
end
local v14 = 1
local v15 = 2
local v16 = 3
local v17 = "4"
local v18 = 31
local v19 = tonumber(v17)
local v20
v20 = v18 % 997
local sign2 = v18 * 3
local v21
local abs2 = f2(v20, 7)
if type(abs2) == "number" then
	local v22 = abs2
	abs2 = math.abs
	abs2 = abs2(v22)
else
	sign2 = math.sign
	sign2 = sign2(abs2)
	v19 = v21 + sign2
	local v23 = v19 % 997
	v19 = warn
	sign2 = f01
	abs2 = f1
	abs2 = abs2(2)
end
v19(f2(sign2, abs2), 10)
