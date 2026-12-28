local v1 = 0
local v2 = {}
local v3 = {n = 3, list = {4, 1, 7}}
local function two(p4)
	return p4, p4 + 1
end
function v3.m(p5, p6)
	p5.n = (p5.n + 1) % 7
	return p6 - p5.n
end
local function f0(p7, p8)
	v2[#v2 + 1] = p8 - p8
	return if p8 ~= 2 and p7 == p7 then (if p7 % 2 == 0 then p8 else 2) else p7
end
local function f1(p9, p10)
	p10 = f0(p10 + f0(p10, p9), if p10 ~= 1 then p9 - p9 else p9) % 997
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
				return if p10 ~= p9 then p10 % 2 == 0 and p10 % 2 == 0 and p10 <= p9 and f0(f0(p10, p10), 6) or f0(f0(p10, p10), 8)
					else p10 % 2 == 0 and p10 <= p9 and f0(f0(p10, p10), 6) or f0(f0(p10, p10), 8)
			end
		end
		v1 += p10 % 5
		p10 = (p9 + i) % 97
	end
	return 1
end
local function f2(p11, p12)
	p11, p12 = two(p12)
	return p12
end
local function f3(p13, p14)
	return (p13 > 2 and p14 or p13) + v1
end
local v15, v16 = 1, 2
local v17
v17 = 3
local v18 = tonumber("4")
if (if v18 % 2 == 0 then 1 else v15) * f3(v18, v18) < f2(v16, v15) - v18 then
	local v19 = f2(v1, 5)
	for i = 1, 1, -1 do
		local v20 = (if v15 % 2 == 0 then -1 * f0(v17, v16) else v16) % 997
		local v21 = f2(if v15 < v18 then (if v15 == v17 then v17 else -3) else v17, v18)
		v15 = (v16 + i) % 97
	end
else
	local v22 = if v15 % 2 == 0 then 1 else 2 - (if v18 < v18 then v15 else v18)
end
v16 = (f3(6 - v17, f3(v16, v18)) + v18) % 997
print(-3, if v17 ~= v16 then f3(v18, 1) else v16 - v18)
local v23 = f1(v17, v15) - v16 - v18
v18 = (f2(f2(3, v16), if v17 % 2 == 0 then v18 else v23) - (v16 == v23 and v23 or 2)) % 997
print(f2(f2(v16, v18), v17), v15)
local v24 = f0(if v16 % 2 == 0 then v15 else v16, 4) * v15
v3.n = (v3.n + v17) % 11
print(v16, 3)
v3.n = (v3.n + v15) % 11
local v25 = (if v16 < f3(v17, v17) then v17 elseif v16 % 2 == 0 then v15 % 2 == 0 and v15 or -1 else v15) % 997
print(2, v16 % 2 == 0 and v16 < v16 and f1(v15, v16) or v17 - 2)
local v26 = v15 % 997
local v27 = f1(#v3.list, v25 <= v15 and f1(v26, v25) or f0(v25, v26)) % 997
print(
	if v25 % 2 ~= 0 then v25 % 2 == 0 and f0(v27, 8) or f0(v26, v26) else f0(v27, 8) or f0(v26, v26),
	f3(v25, v27) - (if v26 % 2 == 0 then v26 else v27)
)
if v26 == 5 then
	v3.n = (v3.n + v26) % 11
end
v27 = f2(f2(if v27 % 2 == 0 then v15 else v15, v26), v26 - v25) % 997
print(f1(f2(v26, v27), f0(v26, v25)), f0(math.abs(v25), if v26 < v25 then v27 else v15))
v15 = (if v27 * 6 == f3(v27, v26) then v15 else v15) % 997
if v15 % 2 == 0 or f2(v15, v15) < f1(v25, v15) then
	v2[#v2 + 1] = v26
end
print(v27, f3(v26, f0(7, 6)))
print(v15, v26, v27, v25, v1, v3.n, #v2, v2[1], v2[#v2])
