local v1 = 0
local v2 = {}
local v3 = {n = 3, list = {4, 1, 7}}
local function two(p4)
	if p4 > 3 then
		return p4 - 1, v1
	end
	return p4, p4 + 1
end
function v3:m(p5)
	if self.n < p5 then
		return self.n
	end
	return p5
end
local function f0(_, p6)
	v1 += p6 % 5
	return if p6 == -1 then -24 else 0
end
local function f1(p7, p8)
	if p8 <= f0(p8 - p8, -3 + p8) then
		v1 += p8 % 5
		local v9, v10 = two(f0(-1, f0(f0(6, p7), f0(p7, p8))))
		p8 = v9
		p8 = v10
	else
		v3.n = (v3.n + p7) % 11
	end
	local v11 = p8 % 2 == 0 and f0(p8, p7) * f0(p8, p8) or f0(f0(p7, p8), p7)
	local v12 = v11 % 997
	return v12
end
local function f2(p13, p14)
	if (if p13 ~= p14 then 3 else p14) == 8 or not p14 ~= p14 then
		local v15 = (v3.n + f0(5, 4)) % 997
	elseif f1(2, 7) < 8 * p14 or p13 < 1 then
		if (p13 == -1 or p13 ~= 8) and 4 > f0(p14, p13) then
			v1 += 1
			if not f0(if p13 < p13 then 4 else p13, 2) then
				local v16 = p14
			end
		elseif ((p13 < p13 or p13 ~= p14) and p14 - p13 or p13) ~= p14 - -2 then
			v1 += p13 % 5
		else
			local v17 = p14 % 997
		end
	elseif p13 % 2 == 0 then
		p14, p13 = two(f1(f1(f1(p14, 4), f1(p14, p14)), v3.n))
	elseif f0(p13, p13) ~= #v3.list and p14 ~= f0(p13, p14) then
		if p14 % 2 == 0 then
			return f0(f1(if p14 < -3 then 2 else 4, f1(p13, 1)), f0(p14 == 6 and p14 or p14, p13))
		end
	else
		local v18
		v18 = 0
		local v19 = f0(p14 - v18, f1(20, p14))
	end
	local v20
	v20 = 995
	return f0(v20, 7) * f0(v20, 0)
end
local function f3(p21, p22)
	local v23, v24 = two((if p22 > 0 then (if p21 % 2 == 0 then 0 else -1) else f1(p21, p22)) + f1(if p21 < p22 then p21 else p22, f0(p21, 8)))
	local v25 = v23
	local v26 = v24
	return f1(f0(v26, p21), p21 * p21)
end
local function f4(p27, p28)
	for k, _ in v3.list do
		v2[#v2 + 1] = f0(f3(p28, f1(3, p28)), v3.n)
		v3.n = (v3.n + p27) % 11
		p27 = (p28 + k) % 97
	end
	for k, _ in v3.list do
		for i = 3, 1, -1 do
			if math.max(-1, if p28 == p27 then 3 else p27) ~= f0(p28, p27) then
				if (if p28 < 1 then (if p27 < p28 then p27 else p28) else f2(4, p28)) == f1(p27, f2(p28, p27)) then
					return f1(f1(f0(p28, p27), 3), (if p27 == p27 then -2 else p28) - (p27 - p27))
				end
				p28 = f3(p27, math.max(p28 % 2 == 0 and p27 or 0, p28)) % 997
			end
			p27 = p28 % 997
			p27 = (p27 + i) % 97
		end
		p27, p28 = two(if (if p28 == p28 then 6 else p27) < p28 + p28 then p28 or p27 else f1(p28 + p27, f3(-1, p28)))
		p28 = (p28 + k) % 97
	end
	return if p27 ~= p28 or p27 ~= -3 then (if p28 < p28 then p27 else p28) or 14 else 14
end
local function f5(p29, _)
	local v30 = p29
	return 5
end
local v31 = 1
local v32
v32 = 2
local v33, v34 = 3, tonumber("4")
v1 += v33 % 5
local v35 = v33
print(v32, v35)
local v36 = 4
v36, v33 = two(v33)
print(f3(f3(v33, v32), v36), f5(v32, f1(v36, v33)))
local v37 = f5(f3(5, f4(5, 0)), 4 + (v31 + v36)) % 997
v1 += v31 % 5
print(if v33 < 7 then v36 else v3:m(v36), v36)
for k, _ in v3.list do
	local v38, v39 = two(v31)
	v36 = v38
	v36 = v39
	v33 = (v37 + k) % 97
end
v31, v33 = two((if v31 > -2 then f1(8, v31) else f2(7, v36)) + f4(v37, v33))
print(f0(f4(v33, v36), f1(v33, v33)), v37)
print(v31, v37, v33, v36, v1, v3.n, #v2, v2[1], v2[#v2])
