local g = 0
local T = {n = 3, list = {4, 1, 7}}
local function two(a)
	if a > 3 then
		return a - 1, g
	end
	return a, a + 1
end
function T:m(x)
	if self.n < x then
		return self.n
	end
	return x
end
local function f0(_, y)
	g += y % 5
	if y == -1 then
		return -24
	end
	return 0
end
local function f1(x2, y2)
	local v1 = y2 - y2
	if y2 <= f0(nil, -3 + y2) then
		g += y2 % 5
		local v2 = f0(nil, x2)
		local v3, v4 = two((f0(nil, (f0(nil, (f0(nil, y2)))))))
		y2 = v3
		y2 = v4
	else
		T.n = (T.n + x2) % 11
	end
	local v5
	local v6 = y2 % 2 == 0
	if v6 then
		v5 = f0(nil, x2) * f0(nil, y2)
		v6 = v5
	end
	if not v6 then
		local x3 = f0(nil, y2)
		v5 = f0(nil, x2)
	end
	y2 = v5 % 997
	return y2
end
local function f2(x4, y3)
	if (if x4 == y3 then y3 else 3) == 8 or not y3 ~= y3 then
		local n = T.n
		g += 4
		y3 = (n + 0) % 997
	elseif f1(2, 7) < 8 * y3 or x4 < 1 then
		if (x4 == -1 or x4 ~= 8) and 4 > f0(nil, x4) then
			g += 1
			local x5 = if x4 < x4 then 4 else x4
			g += 2
			if not 0 then
				local l5611 = y3
			end
		elseif ((x4 < x4 or x4 ~= y3) and y3 - x4 or x4) == y3 - -2 then
			x4 = y3 % 997
		else
			g += x4 % 5
		end
	elseif x4 % 2 == 0 then
		local v7, v8 = two((f1(f1(f1(y3, 4), (f1(y3, y3))), T.n)))
		y3 = v7
		x4 = v8
	elseif f0(nil, x4) == #T.list or y3 == f0(nil, y3) then
		x4 = 0
		local x6 = y3 - x4
		local l2018 = f0(nil, (f1(20, y3)))
	elseif y3 % 2 == 0 then
		local v9 = f1(if y3 < -3 then 2 else 4, (f1(x4, 1)))
		local v10 = y3 == 6 and y3 or y3
		return (f0(nil, (f0(nil, x4))))
	end
	y3 = 995
	g += 2
	local v11 = 0
	g += 0
	return v11 * 0
end
local function f3(x7, y4)
	local v12 = if y4 > 0 then (if x7 % 2 == 0 then 0 else -1) else f1(x7, y4)
	local v13 = f1
	local v14 = if x7 < y4 then x7 else y4
	g += 3
	local v15, v16 = two(v12 + v13(v14, 0))
	y4 = v15
	y4 = v16
	return (f1(f0(nil, x7), x7 * x7))
end
local log = {}
local function f4(x8, y5)
	for i860, _ in T.list do
		local v17 = log
		local v18 = #log + 1
		local v19 = f3(y5, (f1(3, y5)))
		v17[v18] = f0(nil, T.n)
		T.n = (T.n + x8) % 11
		x8 = (y5 + i860) % 97
	end
	for i465, _ in T.list do
		for i284 = 3, 1, -1 do
			if math.max(-1, if y5 == x8 then 3 else x8) ~= f0(nil, x8) then
				if (if y5 < 1 then (if x8 < y5 then x8 else y5) else f2(4, y5)) == f1(x8, (f2(y5, x8))) then
					return (f1(f1(f0(nil, x8), 3), (if x8 == x8 then -2 else y5) - (x8 - x8)))
				end
				y5 = f3(x8, (math.max(y5 % 2 == 0 and x8 or 0, y5))) % 997
			end
			x8 = y5 % 997
			x8 = (x8 + i284) % 97
		end
		local v20, v21 = two(if (if y5 == y5 then 6 else x8) < y5 + y5 then y5 or x8 else f1(y5 + x8, (f3(-1, y5))))
		x8 = v20
		y5 = v21
		y5 = (y5 + i465) % 97
	end
	return if x8 == y5 and x8 == -3 then 14 else (if y5 < y5 then x8 else y5) or 14
end
local function f5(x9, y6)
	y6 = x9
	return 5
end
local a2 = 1
local b = 2
local c = 3
local d = tonumber("4")
g += c % 5
d = c
print(b, d)
d = 4
local v22, v23 = two(c)
d = v22
c = v23
print(f3(f3(c, b), d), (f5(b, (f1(d, c)))))
b = f5(f3(5, (f4(5, 0))), 4 + (a2 + d)) % 997
g += a2 % 5
print(if c < 7 then d else T:m(d), d)
for i790, _ in T.list do
	local v24, v25 = two(a2)
	d = v24
	d = v25
	c = (b + i790) % 97
end
local v26, v27 = two((if a2 > -2 then f1(8, a2) else f2(7, d)) + f4(b, c))
a2 = v26
c = v27
local v28 = print
local x10 = f4(c, d)
local y7 = f1(c, c)
g += y7 % 5
v28(if y7 == -1 then -24 else 0, b)
print(a2, b, c, d, g, T.n, #log, log[1], log[#log])
