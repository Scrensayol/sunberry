local v1 = 0
local v2 = {n = 3, list = {4, 1, 7}}
local function two(p3)
	if p3 > 3 then
		return p3 - 1, v1
	end
	return p3, p3 + 1
end
function v2:m(p4)
	if self.n < p4 then
		return self.n
	end
	return p4
end
local function f0(_, p5)
	v1 += p5 % 5
	if p5 == -1 then
		return -24
	end
	return 0
end
local function f1(p6, p7)
	if p7 <= f0(p7 - p7, -3 + p7) then
		v1 += p7 % 5
		local v8, v9 = two(f0(-1, f0(f0(6, p6), f0(p6, p7))))
		p7 = v8
		p7 = v9
	else
		v2.n = (v2.n + p6) % 11
	end
	return (p7 % 2 == 0 and f0(p7, p6) * f0(p7, p7) or f0(f0(p6, p7), p6)) % 997
end
local v10 = {}
local function f2(p11, p12)
	if (if p11 == p12 then p12 else 3) == 8 or not p12 ~= p12 then
		local v13 = (v2.n + f0(5, 4)) % 997
	elseif f1(2, 7) < 8 * p12 or p11 < 1 then
		if (p11 == -1 or p11 ~= 8) and 4 > f0(p12, p11) then
			v1 += 1
			if not f0(if p11 < p11 then 4 else p11, 2) then
				local v14 = p12
			end
		elseif ((p11 < p11 or p11 ~= p12) and p12 - p11 or p11) == p12 - -2 then
			local v15 = p12 % 997
		else
			v1 += p11 % 5
		end
	elseif p11 % 2 == 0 then
		local v16, v17 = two(f1(f1(f1(p12, 4), f1(p12, p12)), v2.n))
		local v18 = v16
		local v19 = v17
	elseif f0(p11, p11) == #v2.list or p12 == f0(p11, p12) then
		local v20
		v20 = 0
		local v21 = f0(p12 - v20, f1(20, p12))
	elseif p12 % 2 == 0 then
		return f0(f1(if p12 < -3 then 2 else 4, f1(p11, 1)), f0(p12 == 6 and p12 or p12, p11))
	end
	local v22
	v22 = 995
	return f0(v22, 7) * f0(v22, 0)
end
local function f3(p23, p24)
	local v25, v26 = two((if p24 > 0 then (if p23 % 2 == 0 then 0 else -1) else f1(p23, p24)) + f1(if p23 < p24 then p23 else p24, f0(p23, 8)))
	local v27 = v25
	local v28 = v26
	return f1(f0(v28, p23), p23 * p23)
end
local function f4(p29, p30)
	for k, _ in v2.list do
		v10[#v10 + 1] = f0(f3(p30, f1(3, p30)), v2.n)
		v2.n = (v2.n + p29) % 11
		p29 = (p30 + k) % 97
	end
	for k2, _ in v2.list do
		for i = 3, 1, -1 do
			if math.max(-1, if p30 == p29 then 3 else p29) ~= f0(p30, p29) then
				if (if p30 < 1 then (if p29 < p30 then p29 else p30) else f2(4, p30)) == f1(p29, f2(p30, p29)) then
					return f1(f1(f0(p30, p29), 3), (if p29 == p29 then -2 else p30) - (p29 - p29))
				end
				p30 = f3(p29, math.max(p30 % 2 == 0 and p29 or 0, p30)) % 997
			end
			p29 = p30 % 997
			p29 = (p29 + i) % 97
		end
		local v31, v32 = two(if (if p30 == p30 then 6 else p29) < p30 + p30 then p30 or p29 else f1(p30 + p29, f3(-1, p30)))
		p29 = v31
		p30 = v32
		p30 = (p30 + k2) % 97
	end
	return if p29 == p30 and p29 == -3 then 14 else (if p30 < p30 then p29 else p30) or 14
end
local function f5(p33, _)
	local v34 = p33
	return 5
end
local v35
v35 = 1
local v36
v36 = 2
local v37
v37 = 3
local v38 = tonumber("4")
v1 += v37 % 5
local v39 = v37
print(v36, v39)
local v40 = 4
local v41, v42 = two(v37)
local v43 = v41
local v44 = v42
print(f3(f3(v44, v36), v43), f5(v36, f1(v43, v44)))
local v45 = f5(f3(5, f4(5, 0)), 4 + (v35 + v43)) % 997
v1 += v35 % 5
print(if v44 < 7 then v43 else v2:m(v43), v43)
for k3, _ in v2.list do
	local v46, v47 = two(v35)
	v43 = v46
	v43 = v47
	v44 = (v45 + k3) % 97
end
local v48, v49 = two((if v35 > -2 then f1(8, v35) else f2(7, v43)) + f4(v45, v44))
local v50 = v48
local v51 = v49
print(f0(f4(v51, v43), f1(v51, v51)), v45)
print(v50, v45, v51, v43, v1, v2.n, #v10, v10[1], v10[#v10])
