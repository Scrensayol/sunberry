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
	local v11 = f0(p10 + f0(p10, p9), if p10 == 1 then p9 else p9 - p9) % 997
	for i = 1, 1, -1 do
		if f0(v11, v11) >= -3 or p9 < 4 or v11 % 2 == 0 and p9 < p9 then
			if
				f0(v11, p9 * 1) ~= f0(p9, p9) - v11
				and f0(if p9 <= p9 then -2 else p9, f0(0, p9)) <= (if p9 <= 2 then v11 elseif v11 < v11 then p9 else 0)
			then
				return f0(f0(v11, 7), 1) + v11
			end
		elseif p9 == 7 then
			v11 = p9 % 997
		elseif (if v11 <= -3 then f0(p9, v11) else v11) > math.abs(8) - (v11 + v11) then
			if 4 > (if p9 < v11 then 1 else 8) * 3 then
				return p9
			end
			if v11 >= 6 and v11 % 2 == 0 and p9 % 2 == 0 and not p9 % 2 == 0 then
				return if v11 == p9 then v11 % 2 == 0 and v11 <= p9 and f0(f0(v11, v11), 6) or f0(f0(v11, v11), 8)
					else v11 % 2 == 0 and v11 % 2 == 0 and v11 <= p9 and f0(f0(v11, v11), 6) or f0(f0(v11, v11), 8)
			end
		end
		v1 += v11 % 5
		v11 = (p9 + i) % 97
	end
	return 1
end
local function f2(_, p12)
	local v13, v14 = two(p12)
	local v15 = v13
	return v14
end
local function f3(p16, p17)
	return (p16 > 2 and p17 or p16) + v1
end
local v18 = 1
local v19
v19 = 2
local v20
v20 = 3
local v21
v21 = tonumber("4")
if (if v21 % 2 == 0 then 1 else v18) * f3(v21, v21) < f2(v19, v18) - v21 then
	local v22 = f2(v1, 5)
	for i2 = 1, 1, -1 do
		local v23 = (if v18 % 2 == 0 then -1 * f0(v20, v19) else v19) % 997
		local v24 = f2(if v18 < v21 and v18 ~= v20 then -3 else v20, v21)
		v18 = (v19 + i2) % 97
	end
else
	local v25 = if v18 % 2 == 0 then 1 else 2 - (if v21 < v21 then v18 else v21)
end
local v26 = (f3(6 - v20, f3(v19, v21)) + v21) % 997
print(-3, if v20 == v26 then v26 - v21 else f3(v21, 1))
local v27 = f1(v20, v18) - v26 - v21
local v28 = (f2(f2(3, v26), if v20 % 2 == 0 then v21 else v27) - (v26 == v27 and v27 or 2)) % 997
print(f2(f2(v26, v28), v20), v18)
local v29 = f0(if v26 % 2 == 0 then v18 else v26, 4) * v18
v2.n = (v2.n + v20) % 11
print(v26, 3)
v2.n = (v2.n + v18) % 11
local v30 = (if v26 < f3(v20, v20) then v20 elseif v26 % 2 == 0 then v18 % 2 == 0 and v18 or -1 else v18) % 997
print(2, v26 % 2 == 0 and v26 < v26 and f1(v18, v26) or v20 - 2)
local v31 = v18 % 997
local v32 = f1(#v2.list, v30 <= v18 and f1(v31, v30) or f0(v30, v31)) % 997
print(
	if v30 % 2 == 0 then f0(v32, 8) or f0(v31, v31) else v30 % 2 == 0 and f0(v32, 8) or f0(v31, v31),
	f3(v30, v32) - (if v31 % 2 == 0 then v31 else v32)
)
if v31 == 5 then
	v2.n = (v2.n + v31) % 11
end
local v33 = f2(f2(if v32 % 2 == 0 then v18 else v18, v31), v31 - v30) % 997
print(f1(f2(v31, v33), f0(v31, v30)), f0(math.abs(v30), if v31 < v30 then v33 else v18))
local v34 = (if v33 * 6 == f3(v33, v31) then v18 else v18) % 997
if v34 % 2 == 0 or f2(v34, v34) < f1(v30, v34) then
	v6[#v6 + 1] = v31
end
print(v33, f3(v31, f0(7, 6)))
print(v34, v31, v33, v30, v1, v2.n, #v6, v6[1], v6[#v6])
