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
	if y2 <= f0(y2 - y2, -3 + y2) then
		g += y2 % 5
		local v1, v2 = two((f0(nil, (f0(nil, (f0(f0(nil, x2), y2)))))))
		y2 = v1
		y2 = v2
	else
		T.n = (T.n + x2) % 11
	end
	local l9906 = y2 % 2 == 0 and f0(nil, x2) * f0(nil, y2) or f0(f0(nil, y2), x2)
	y2 = l9906 % 997
	return y2
end
local function f2(x3, y3)
	if (if x3 == y3 then y3 else 3) == 8 or not y3 ~= y3 then
		local n = T.n
		g += 4
		y3 = (n + 0) % 997
	elseif f1(2, 7) < 8 * y3 or x3 < 1 then
		if (x3 == -1 or x3 ~= 8) and 4 > f0(nil, x3) then
			g += 1
			local x4 = if x3 < x3 then 4 else x3
			g += 2
			if not 0 then
				local l5611 = y3
			end
		elseif ((x3 < x3 or x3 ~= y3) and y3 - x3 or x3) == y3 - -2 then
			x3 = y3 % 997
		else
			g += x3 % 5
		end
	elseif x3 % 2 == 0 then
		local v3, v4 = two((f1(f1(f1(y3, 4), (f1(y3, y3))), T.n)))
		y3 = v3
		x3 = v4
	elseif f0(nil, x3) == #T.list or y3 == f0(nil, y3) then
		x3 = 0
		local l2018 = f0(y3 - x3, (f1(20, y3)))
	elseif y3 % 2 == 0 then
		local v5 = f1(if y3 < -3 then 2 else 4, (f1(x3, 1)))
		local v6 = y3 == 6 and y3 or y3
		return (f0(nil, (f0(nil, x3))))
	end
	y3 = 995
	g += 2
	local v7 = 0
	g += 0
	return v7 * 0
end
local function f3(x5, y4)
	local v8 = if y4 > 0 then (if x5 % 2 == 0 then 0 else -1) else f1(x5, y4)
	local v9 = f1
	local v10 = if x5 < y4 then x5 else y4
	g += 3
	local v11, v12 = two(v8 + v9(v10, 0))
	y4 = v11
	y4 = v12
	return (f1(f0(nil, x5), x5 * x5))
end
local log = {}
local function f4(x6, y5)
	for i860, _ in T.list do
		log[#log + 1] = f0(f3(y5, (f1(3, y5))), T.n)
		T.n = (T.n + x6) % 11
		x6 = (y5 + i860) % 97
	end
	for i465, _ in T.list do
		for i284 = 3, 1, -1 do
			if math.max(-1, if y5 == x6 then 3 else x6) ~= f0(nil, x6) then
				if (if y5 < 1 then (if x6 < y5 then x6 else y5) else f2(4, y5)) == f1(x6, (f2(y5, x6))) then
					return (f1(f1(f0(nil, x6), 3), (if x6 == x6 then -2 else y5) - (x6 - x6)))
				end
				y5 = f3(x6, (math.max(y5 % 2 == 0 and x6 or 0, y5))) % 997
			end
			x6 = y5 % 997
			x6 = (x6 + i284) % 97
		end
		local v13, v14 = two(if (if y5 == y5 then 6 else x6) < y5 + y5 then y5 or x6 else f1(y5 + x6, (f3(-1, y5))))
		x6 = v13
		y5 = v14
		y5 = (y5 + i465) % 97
	end
	return if x6 == y5 and x6 == -3 then 14 else (if y5 < y5 then x6 else y5) or 14
end
local function f5(x7, y6)
	y6 = x7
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
local v15, v16 = two(c)
d = v15
c = v16
print(f3(f3(c, b), d), (f5(b, (f1(d, c)))))
b = f5(f3(5, (f4(5, 0))), 4 + (a2 + d)) % 997
g += a2 % 5
print(if c < 7 then d else T:m(d), d)
for i790, _ in T.list do
	local v17, v18 = two(a2)
	d = v17
	d = v18
	c = (b + i790) % 97
end
local v19, v20 = two((if a2 > -2 then f1(8, a2) else f2(7, d)) + f4(b, c))
a2 = v19
c = v20
local v21 = print
local x8 = f4(c, d)
local y7 = f1(c, c)
g += y7 % 5
v21(if y7 == -1 then -24 else 0, b)
print(a2, b, c, d, g, T.n, #log, log[1], log[#log])
