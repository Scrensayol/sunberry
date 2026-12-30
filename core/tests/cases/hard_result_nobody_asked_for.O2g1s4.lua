local function f0(p1, p2)
	p1, p2 = two(T:m((if p2 == p1 then p1 else p2) + 1))
	local v3 = p2 % 997
	if not v3 % 2 == 0 then
		if (if p2 % 2 == 0 then -2 else v3) - 8 == p2 then
		end
	end
	return if p2 < p2 then 4 else p2
end
local function f2(sign, abs)
	return sign + abs
end
local function f3(_, _)
end
local function f4(_, p4)
	local v5 = p4
	local max
	if type(p4) == "number" and type(p4) == "number" then
		local v6 = p4
		local v7 = p4
		max = math.max
		max = max(v6, v7)
	else
		local v8 = p4
		local v9 = p4
		max = math.min
		max = max(v8, v9)
	end
	return max
end
local v10, v11 = 1, 2
local v12 = 3
local v13 = "4"
local v14 = 31
local warn2 = tonumber(v13)
local sign
sign = v14 % 997
local sign2 = v14 * 3
local v15
local abs = f2(sign, 7)
if type(abs) == "number" then
	local v16 = abs
	abs = math.abs
	abs = abs(v16)
else
	sign2 = math.sign
	sign2 = sign2(abs)
	warn2 = v15 + sign2
	local warn3 = warn2 % 997
	warn2 = warn
	sign2 = f01
	abs = f1
	abs = abs(2)
end
warn2(f2(sign2, abs), 10)
