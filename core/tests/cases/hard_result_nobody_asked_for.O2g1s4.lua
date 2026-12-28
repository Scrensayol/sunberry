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
	local v6
	if type(p4) == "number" and type(p4) == "number" then
		local v7 = p4
		local v8 = p4
		v6 = math.max
		v6 = v6(v7, v8)
	else
		local v9 = p4
		local v10 = p4
		v6 = math.min
		v6 = v6(v9, v10)
	end
	return v6
end
local v11, v12 = 1, 2
local v13 = 3
local v14 = "4"
local v15 = 31
local v16 = tonumber(v14)
local v17
v17 = v15 % 997
local sign = v15 * 3
local v18
local abs = f2(v17, 7)
if type(abs) == "number" then
	local v19 = abs
	abs = math.abs
	abs = abs(v19)
else
	sign = math.sign
	sign = sign(abs)
	v16 = v18 + sign
	local v20 = v16 % 997
	v16 = warn
	sign = f01
	abs = f1
	abs = abs(2)
end
v16(f2(sign, abs), 10)
