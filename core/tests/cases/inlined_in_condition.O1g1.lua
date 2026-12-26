local v1 = 0
local v2 = {n = 3, list = {4, 1, 7}}
local function two(p3)
	return p3, p3 + 1
end
function v2.m(p4, p5)
	p4.n = (p4.n + 1) % 7
	return p5 - p4.n
end
local v6 = {}
local function f0(p7, p8)
	v6[#v6 + 1] = p8 - p8
	if p8 ~= 2 and p7 == p7 then
		if p7 % 2 == 0 then
			return p8
		end
		return 2
	end
	return p7
end
local function f1(p9, p10)
	p10 = f0(p10 + f0(p10, p9), if p10 == 1 then p9 else p9 - p9) % 997
	for i = 1, 1, -1 do
		if f0(p10, p10) >= -3 or p9 < 4 or p10 % 2 == 0 and p9 < p9 then
			if
				f0(p10, p9 * 1) ~= f0(p9, p9) - p10
				and f0(if p9 <= p9 then -2 else p9, f0(0, p9)) <= (if p9 <= 2 then p10 elseif p10 < p10 then p9 else 0)
			then
				return f0(f0(p10, 7), 1) + p10
			end
		elseif p9 == 7 then
			p10 = p9 % 997
		elseif (if p10 <= -3 then f0(p9, p10) else p10) > math.abs(8) - (p10 + p10) then
			if 4 > (if p9 < p10 then 1 else 8) * 3 then
				return p9
			end
			if p10 >= 6 and p10 % 2 == 0 and p9 % 2 == 0 and not p9 % 2 == 0 then
				return if p10 == p9 then p10 % 2 == 0 and p10 <= p9 and f0(f0(p10, p10), 6) or f0(f0(p10, p10), 8)
					else p10 % 2 == 0 and p10 % 2 == 0 and p10 <= p9 and f0(f0(p10, p10), 6) or f0(f0(p10, p10), 8)
			end
		end
		v1 += p10 % 5
		p10 = (p9 + i) % 97
	end
	return 1
end
local function f2(_, p11)
	local v12, v13 = two(p11)
	local v14 = v12
	return v13
end
local function f3(p15, p16)
	return (p15 > 2 and p16 or p15) + v1
end
local v17 = 1
local v18
v18 = 2
local v19
v19 = 3
local v20
v20 = tonumber("4")
if (if v20 % 2 == 0 then 1 else v17) * f3(v20, v20) < f2(v18, v17) - v20 then
	local v21 = f2(v1, 5)
	for i2 = 1, 1, -1 do
		local v22 = (if v17 % 2 == 0 then -1 * f0(v19, v18) else v18) % 997
		local v23 = f2(if v17 < v20 and v17 ~= v19 then -3 else v19, v20)
		v17 = (v18 + i2) % 97
	end
else
	local v24 = if v17 % 2 == 0 then 1 else 2 - (if v20 < v20 then v17 else v20)
end
v18 = (f3(6 - v19, f3(v18, v20)) + v20) % 997
print(-3, if v19 == v18 then v18 - v20 else f3(v20, 1))
local v25 = f1(v19, v17) - v18 - v20
v20 = (f2(f2(3, v18), if v19 % 2 == 0 then v20 else v25) - (v18 == v25 and v25 or 2)) % 997
print(f2(f2(v18, v20), v19), v17)
local v26 = f0(if v18 % 2 == 0 then v17 else v18, 4) * v17
v2.n = (v2.n + v19) % 11
print(v18, 3)
v2.n = (v2.n + v17) % 11
local v27 = (if v18 < f3(v19, v19) then v19 elseif v18 % 2 == 0 then v17 % 2 == 0 and v17 or -1 else v17) % 997
print(2, v18 % 2 == 0 and v18 < v18 and f1(v17, v18) or v19 - 2)
local v28 = v17 % 997
local v29 = f1(#v2.list, v27 <= v17 and f1(v28, v27) or f0(v27, v28)) % 997
print(
	if v27 % 2 == 0 then f0(v29, 8) or f0(v28, v28) else v27 % 2 == 0 and f0(v29, 8) or f0(v28, v28),
	f3(v27, v29) - (if v28 % 2 == 0 then v28 else v29)
)
if v28 == 5 then
	v2.n = (v2.n + v28) % 11
end
v29 = f2(f2(if v29 % 2 == 0 then v17 else v17, v28), v28 - v27) % 997
print(f1(f2(v28, v29), f0(v28, v27)), f0(math.abs(v27), if v28 < v27 then v29 else v17))
v17 = (if v29 * 6 == f3(v29, v28) then v17 else v17) % 997
if v17 % 2 == 0 or f2(v17, v17) < f1(v27, v17) then
	v6[#v6 + 1] = v28
end
print(v29, f3(v28, f0(7, 6)))
print(v17, v28, v29, v27, v1, v2.n, #v6, v6[1], v6[#v6])
