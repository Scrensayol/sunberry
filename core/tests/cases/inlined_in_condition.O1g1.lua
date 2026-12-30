local count = 0
local v1 = {}
local v2 = {n = 3, list = {4, 1, 7}}
local function two(p3)
	return p3, p3 + 1
end
function v2.m(p4, p5)
	p4.n = (p4.n + 1) % 7
	return p5 - p4.n
end
local function f0(p6, p7)
	v1[#v1 + 1] = p7 - p7
	return if p7 ~= 2 and p6 == p6 then (if p6 % 2 == 0 then p7 else 2) else p6
end
local function f1(p8, p9)
	p9 = f0(p9 + f0(p9, p8), if p9 ~= 1 then p8 - p8 else p8) % 997
	for i = 1, 1, -1 do
		if f0(p9, p9) >= -3 or p8 < 4 or p9 % 2 == 0 and p8 < p8 then
			if
				f0(p9, p8 * 1) ~= f0(p8, p8) - p9
				and f0(if p8 <= p8 then -2 else p8, f0(0, p8)) <= (if p8 <= 2 then p9 elseif p9 < p9 then p8 else 0)
			then
				return f0(f0(p9, 7), 1) + p9
			end
		elseif p8 == 7 then
			p9 = p8 % 997
		elseif (if p9 <= -3 then f0(p8, p9) else p9) > math.abs(8) - (p9 + p9) then
			if 4 > (if p8 < p9 then 1 else 8) * 3 then
				return p8
			end
			if p9 >= 6 and p9 % 2 == 0 and p8 % 2 == 0 and not p8 % 2 == 0 then
				return if p9 ~= p8 then p9 % 2 == 0 and p9 % 2 == 0 and p9 <= p8 and f0(f0(p9, p9), 6) or f0(f0(p9, p9), 8)
					else p9 % 2 == 0 and p9 <= p8 and f0(f0(p9, p9), 6) or f0(f0(p9, p9), 8)
			end
		end
		count += p9 % 5
		p9 = (p8 + i) % 97
	end
	return 1
end
local function f2(count2, p10)
	count2, p10 = two(p10)
	return p10
end
local function f3(p11, p12)
	return (p11 > 2 and p12 or p11) + count
end
local v13, v14 = 1, 2
local v15
v15 = 3
local v16 = tonumber("4")
if (if v16 % 2 == 0 then 1 else v13) * f3(v16, v16) < f2(v14, v13) - v16 then
	local v17 = f2(count, 5)
	for i = 1, 1, -1 do
		local v18 = (if v13 % 2 == 0 then -1 * f0(v15, v14) else v14) % 997
		local v19 = f2(if v13 < v16 then (if v13 == v15 then v15 else -3) else v15, v16)
		v13 = (v14 + i) % 97
	end
else
	local v20 = if v13 % 2 == 0 then 1 else 2 - (if v16 < v16 then v13 else v16)
end
v14 = (f3(6 - v15, f3(v14, v16)) + v16) % 997
print(-3, if v15 ~= v14 then f3(v16, 1) else v14 - v16)
local v21 = f1(v15, v13) - v14 - v16
v16 = (f2(f2(3, v14), if v15 % 2 == 0 then v16 else v21) - (v14 == v21 and v21 or 2)) % 997
print(f2(f2(v14, v16), v15), v13)
local v22 = f0(if v14 % 2 == 0 then v13 else v14, 4) * v13
v2.n = (v2.n + v15) % 11
print(v14, 3)
v2.n = (v2.n + v13) % 11
local v23 = (if v14 < f3(v15, v15) then v15 elseif v14 % 2 == 0 then v13 % 2 == 0 and v13 or -1 else v13) % 997
print(2, v14 % 2 == 0 and v14 < v14 and f1(v13, v14) or v15 - 2)
local v24 = v13 % 997
local v25 = f1(#v2.list, v23 <= v13 and f1(v24, v23) or f0(v23, v24)) % 997
print(
	if v23 % 2 ~= 0 then v23 % 2 == 0 and f0(v25, 8) or f0(v24, v24) else f0(v25, 8) or f0(v24, v24),
	f3(v23, v25) - (if v24 % 2 == 0 then v24 else v25)
)
if v24 == 5 then
	v2.n = (v2.n + v24) % 11
end
v25 = f2(f2(if v25 % 2 == 0 then v13 else v13, v24), v24 - v23) % 997
print(f1(f2(v24, v25), f0(v24, v23)), f0(math.abs(v23), if v24 < v23 then v25 else v13))
v13 = (if v25 * 6 == f3(v25, v24) then v13 else v13) % 997
if v13 % 2 == 0 or f2(v13, v13) < f1(v23, v13) then
	v1[#v1 + 1] = v24
end
print(v25, f3(v24, f0(7, 6)))
print(v13, v24, v25, v23, count, v2.n, #v1, v1[1], v1[#v1])
