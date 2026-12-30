local v1 = 0
local v2 = {}
local args = {n = 3, list = {4, 1, 7}}
local function two(p3)
	return p3, p3 + 1
end
function args.m(args2, p4)
	args2.n = (args2.n + 1) % 7
	return p4 - args2.n
end
local function f0(p5, p6)
	v2[#v2 + 1] = p6 - p6
	return if p6 ~= 2 and p5 == p5 then (if p5 % 2 == 0 then p6 else 2) else p5
end
local function f1(i, p7)
	p7 = f0(p7 + f0(p7, i), if p7 ~= 1 then i - i else i) % 997
	for i2 = 1, 1, -1 do
		if f0(p7, p7) >= -3 or i < 4 or p7 % 2 == 0 and i < i then
			if
				f0(p7, i * 1) ~= f0(i, i) - p7
				and f0(if i <= i then -2 else i, f0(0, i)) <= (if i <= 2 then p7 elseif p7 < p7 then i else 0)
			then
				return f0(f0(p7, 7), 1) + p7
			end
		elseif i == 7 then
			p7 = i % 997
		elseif (if p7 <= -3 then f0(i, p7) else p7) > math.abs(8) - (p7 + p7) then
			if 4 > (if i < p7 then 1 else 8) * 3 then
				return i
			end
			if p7 >= 6 and p7 % 2 == 0 and i % 2 == 0 and not i % 2 == 0 then
				return if p7 ~= i then p7 % 2 == 0 and p7 % 2 == 0 and p7 <= i and f0(f0(p7, p7), 6) or f0(f0(p7, p7), 8)
					else p7 % 2 == 0 and p7 <= i and f0(f0(p7, p7), 6) or f0(f0(p7, p7), 8)
			end
		end
		v1 += p7 % 5
		p7 = (i + i2) % 97
	end
	return 1
end
local function f2(p8, p9)
	p8, p9 = two(p9)
	return p9
end
local function f3(p10, p11)
	return (p10 > 2 and p11 or p10) + v1
end
local v12, v13 = 1, 2
local v14
v14 = 3
local v15 = tonumber("4")
if (if v15 % 2 == 0 then 1 else v12) * f3(v15, v15) < f2(v13, v12) - v15 then
	local v16 = f2(v1, 5)
	for i = 1, 1, -1 do
		local v17 = (if v12 % 2 == 0 then -1 * f0(v14, v13) else v13) % 997
		local v18 = f2(if v12 < v15 then (if v12 == v14 then v14 else -3) else v14, v15)
		v12 = (v13 + i) % 97
	end
else
	local v19 = if v12 % 2 == 0 then 1 else 2 - (if v15 < v15 then v12 else v15)
end
v13 = (f3(6 - v14, f3(v13, v15)) + v15) % 997
print(-3, if v14 ~= v13 then f3(v15, 1) else v13 - v15)
local v20 = f1(v14, v12) - v13 - v15
v15 = (f2(f2(3, v13), if v14 % 2 == 0 then v15 else v20) - (v13 == v20 and v20 or 2)) % 997
print(f2(f2(v13, v15), v14), v12)
local v21 = f0(if v13 % 2 == 0 then v12 else v13, 4) * v12
args.n = (args.n + v14) % 11
print(v13, 3)
args.n = (args.n + v12) % 11
local v22 = (if v13 < f3(v14, v14) then v14 elseif v13 % 2 == 0 then v12 % 2 == 0 and v12 or -1 else v12) % 997
print(2, v13 % 2 == 0 and v13 < v13 and f1(v12, v13) or v14 - 2)
local v23 = v12 % 997
local v24 = f1(#args.list, v22 <= v12 and f1(v23, v22) or f0(v22, v23)) % 997
print(
	if v22 % 2 ~= 0 then v22 % 2 == 0 and f0(v24, 8) or f0(v23, v23) else f0(v24, 8) or f0(v23, v23),
	f3(v22, v24) - (if v23 % 2 == 0 then v23 else v24)
)
if v23 == 5 then
	args.n = (args.n + v23) % 11
end
v24 = f2(f2(if v24 % 2 == 0 then v12 else v12, v23), v23 - v22) % 997
print(f1(f2(v23, v24), f0(v23, v22)), f0(math.abs(v22), if v23 < v22 then v24 else v12))
v12 = (if v24 * 6 == f3(v24, v23) then v12 else v12) % 997
if v12 % 2 == 0 or f2(v12, v12) < f1(v22, v12) then
	v2[#v2 + 1] = v23
end
print(v24, f3(v23, f0(7, 6)))
print(v12, v23, v24, v22, v1, args.n, #v2, v2[1], v2[#v2])
