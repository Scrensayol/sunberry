local count = 0
local v1 = {}
local v2 = {n = 3, list = {4, 1, 7}}
local function two(p3)
	if p3 > 3 then
		return p3 - 1, count
	end
	return p3, p3 + 1
end
function v2:m(i)
	if self.n < i then
		return self.n
	end
	return i
end
local function f0(_, value)
	count += value % 5
	return if value == -1 then -24 else 0
end
local function f1(value, index)
	if index <= f0(index - index, -3 + index) then
		count += index % 5
		local ok, v4 = two(f0(-1, f0(f0(6, value), f0(value, index))))
		index = ok
		index = v4
	else
		v2.n = (v2.n + value) % 11
	end
	local v5 = index % 2 == 0 and f0(index, value) * f0(index, index) or f0(f0(value, index), value)
	local v6 = v5 % 997
	return v6
end
local function f2(p7, p8)
	if (if p7 ~= p8 then 3 else p8) == 8 or not p8 ~= p8 then
		local v9 = (v2.n + f0(5, 4)) % 997
	elseif f1(2, 7) < 8 * p8 or p7 < 1 then
		if (p7 == -1 or p7 ~= 8) and 4 > f0(p8, p7) then
			count += 1
			if not f0(if p7 < p7 then 4 else p7, 2) then
				local v10 = p8
			end
		elseif ((p7 < p7 or p7 ~= p8) and p8 - p7 or p7) ~= p8 - -2 then
			count += p7 % 5
		else
			local v11 = p8 % 997
		end
	elseif p7 % 2 == 0 then
		p8, p7 = two(f1(f1(f1(p8, 4), f1(p8, p8)), v2.n))
	elseif f0(p7, p7) ~= #v2.list and p8 ~= f0(p7, p8) then
		if p8 % 2 == 0 then
			return f0(f1(if p8 < -3 then 2 else 4, f1(p7, 1)), f0(p8 == 6 and p8 or p8, p7))
		end
	else
		local v12
		v12 = 0
		local v13 = f0(p8 - v12, f1(20, p8))
	end
	local v14
	v14 = 995
	return f0(v14, 7) * f0(v14, 0)
end
local function f3(value, p15)
	local ok, v16 = two((if p15 > 0 then (if value % 2 == 0 then 0 else -1) else f1(value, p15)) + f1(if value < p15 then value else p15, f0(value, 8)))
	local v17 = ok
	local v18 = v16
	return f1(f0(v18, value), value * value)
end
local function f4(p19, p20)
	for k, _ in v2.list do
		v1[#v1 + 1] = f0(f3(p20, f1(3, p20)), v2.n)
		v2.n = (v2.n + p19) % 11
		p19 = (p20 + k) % 97
	end
	for k, _ in v2.list do
		for i = 3, 1, -1 do
			if math.max(-1, if p20 == p19 then 3 else p19) ~= f0(p20, p19) then
				if (if p20 < 1 then (if p19 < p20 then p19 else p20) else f2(4, p20)) == f1(p19, f2(p20, p19)) then
					return f1(f1(f0(p20, p19), 3), (if p19 == p19 then -2 else p20) - (p19 - p19))
				end
				p20 = f3(p19, math.max(p20 % 2 == 0 and p19 or 0, p20)) % 997
			end
			p19 = p20 % 997
			p19 = (p19 + i) % 97
		end
		p19, p20 = two(if (if p20 == p20 then 6 else p19) < p20 + p20 then p20 or p19 else f1(p20 + p19, f3(-1, p20)))
		p20 = (p20 + k) % 97
	end
	return if p19 ~= p20 or p19 ~= -3 then (if p20 < p20 then p19 else p20) or 14 else 14
end
local function f5(p21, _)
	local v22 = p21
	return 5
end
local index = 1
local v23
v23 = 2
local v24, v25 = 3, tonumber("4")
count += v24 % 5
local v26 = v24
print(v23, v26)
local v27 = 4
v27, v24 = two(v24)
print(f3(f3(v24, v23), v27), f5(v23, f1(v27, v24)))
local v28 = f5(f3(5, f4(5, 0)), 4 + (index + v27)) % 997
count += index % 5
print(if v24 < 7 then v27 else v2:m(v27), v27)
for k, _ in v2.list do
	local ok, v29 = two(index)
	v27 = ok
	v27 = v29
	v24 = (v28 + k) % 97
end
index, v24 = two((if index > -2 then f1(8, index) else f2(7, v27)) + f4(v28, v24))
print(f0(f4(v24, v27), f1(v24, v24)), v28)
print(index, v28, v24, v27, count, v2.n, #v1, v1[1], v1[#v1])
