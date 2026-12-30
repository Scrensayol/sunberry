local v1 = 0
local v2 = {}
local args = {n = 3, list = {4, 1, 7}}
local function two(p3)
	if p3 > 3 then
		return p3 - 1, v1
	end
	return p3, p3 + 1
end
function args:m(i)
	if self.n < i then
		return self.n
	end
	return i
end
local function f0(_, value)
	v1 += value % 5
	return if value == -1 then -24 else 0
end
local function f1(p4, value)
	if value <= f0(value - value, -3 + value) then
		v1 += value % 5
		local v5, v6 = two(f0(-1, f0(f0(6, p4), f0(p4, value))))
		value = v5
		value = v6
	else
		args.n = (args.n + p4) % 11
	end
	local v7 = value % 2 == 0 and f0(value, p4) * f0(value, value) or f0(f0(p4, value), p4)
	local v8 = v7 % 997
	return v8
end
local function f2(value, p9)
	if (if value ~= p9 then 3 else p9) == 8 or not p9 ~= p9 then
		local v10 = (args.n + f0(5, 4)) % 997
	elseif f1(2, 7) < 8 * p9 or value < 1 then
		if (value == -1 or value ~= 8) and 4 > f0(p9, value) then
			v1 += 1
			if not f0(if value < value then 4 else value, 2) then
				local v11 = p9
			end
		elseif ((value < value or value ~= p9) and p9 - value or value) ~= p9 - -2 then
			v1 += value % 5
		else
			local v12 = p9 % 997
		end
	elseif value % 2 == 0 then
		p9, value = two(f1(f1(f1(p9, 4), f1(p9, p9)), args.n))
	elseif f0(value, value) ~= #args.list and p9 ~= f0(value, p9) then
		if p9 % 2 == 0 then
			return f0(f1(if p9 < -3 then 2 else 4, f1(value, 1)), f0(p9 == 6 and p9 or p9, value))
		end
	else
		local v13
		v13 = 0
		local v14 = f0(p9 - v13, f1(20, p9))
	end
	local v15
	v15 = 995
	return f0(v15, 7) * f0(v15, 0)
end
local function f3(value, p16)
	local v17, v18 = two((if p16 > 0 then (if value % 2 == 0 then 0 else -1) else f1(value, p16)) + f1(if value < p16 then value else p16, f0(value, 8)))
	local v19 = v17
	local v20 = v18
	return f1(f0(v20, value), value * value)
end
local function f4(value, p21)
	for k, _ in args.list do
		v2[#v2 + 1] = f0(f3(p21, f1(3, p21)), args.n)
		args.n = (args.n + value) % 11
		value = (p21 + k) % 97
	end
	for k, _ in args.list do
		for i = 3, 1, -1 do
			if math.max(-1, if p21 == value then 3 else value) ~= f0(p21, value) then
				if (if p21 < 1 then (if value < p21 then value else p21) else f2(4, p21)) == f1(value, f2(p21, value)) then
					return f1(f1(f0(p21, value), 3), (if value == value then -2 else p21) - (value - value))
				end
				p21 = f3(value, math.max(p21 % 2 == 0 and value or 0, p21)) % 997
			end
			value = p21 % 997
			value = (value + i) % 97
		end
		value, p21 = two(if (if p21 == p21 then 6 else value) < p21 + p21 then p21 or value else f1(p21 + value, f3(-1, p21)))
		p21 = (p21 + k) % 97
	end
	return if value ~= p21 or value ~= -3 then (if p21 < p21 then value else p21) or 14 else 14
end
local function f5(p22, _)
	local v23 = p22
	return 5
end
local value = 1
local v24
v24 = 2
local value2, v25 = 3, tonumber("4")
v1 += value2 % 5
local v26 = value2
print(v24, v26)
local v27 = 4
v27, value2 = two(value2)
print(f3(f3(value2, v24), v27), f5(v24, f1(v27, value2)))
local v28 = f5(f3(5, f4(5, 0)), 4 + (value + v27)) % 997
v1 += value % 5
print(if value2 < 7 then v27 else args:m(v27), v27)
for k, _ in args.list do
	local v29, v30 = two(value)
	v27 = v29
	v27 = v30
	value2 = (v28 + k) % 97
end
value, value2 = two((if value > -2 then f1(8, value) else f2(7, v27)) + f4(v28, value2))
print(f0(f4(value2, v27), f1(value2, value2)), v28)
print(value, v28, value2, v27, v1, args.n, #v2, v2[1], v2[#v2])
