local g = 0
local log = {}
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
local function f0(x, y)
	g += y % 5
	return if y == -1 then -24 else 0
end
local function f1(x, y)
	if y <= f0(y - y, -3 + y) then
		g += y % 5
		local v1, v2 = two(f0(nil, f0(nil, f0(f0(nil, x), y))))
		y = v1
		y = v2
	else
		T.n = (T.n + x) % 11
	end
	local l9906 = y % 2 == 0 and f0(nil, x) * f0(nil, y) or f0(f0(nil, y), x)
	y = l9906 % 997
	return y
end
local function f2(x, y)
	if (if x ~= y then 3 else y) == 8 or not y ~= y then
		local n = T.n
		g += 4
		y = (n + 0) % 997
	elseif f1(2, 7) < 8 * y or x < 1 then
		if (x == -1 or x ~= 8) and 4 > f0(nil, x) then
			g += 1
			local x2 = if x < x then 4 else x
			g += 2
			if not 0 then
				local l5611 = y
			end
		elseif ((x < x or x ~= y) and y - x or x) ~= y - -2 then
			g += x % 5
		else
			x = y % 997
		end
	elseif x % 2 == 0 then
		local v3, v4 = two(f1(f1(f1(y, 4), f1(y, y)), T.n))
		y = v3
		x = v4
	elseif f0(nil, x) ~= #T.list and y ~= f0(nil, y) then
		if y % 2 == 0 then
			local v5 = f1(if y < -3 then 2 else 4, f1(x, 1))
			local v6 = y == 6 and y or y
			return f0(nil, f0(nil, x))
		end
	else
		x = 0
		local l2018 = f0(y - x, f1(20, y))
	end
	y = 995
	g += 2
	local v7 = 0
	g += 0
	return v7 * 0
end
local function f3(x, y)
	local v8 = if y > 0 then (if x % 2 == 0 then 0 else -1) else f1(x, y)
	local v9 = f1
	local v10 = if x < y then x else y
	g += 3
	local v11, v12 = two(v8 + v9(v10, 0))
	y = v11
	y = v12
	return f1(f0(nil, x), x * x)
end
local function f4(x, y)
	for i860, _ in T.list do
		log[#log + 1] = f0(f3(y, f1(3, y)), T.n)
		T.n = (T.n + x) % 11
		x = (y + i860) % 97
	end
	for i465, _ in T.list do
		for i284 = 3, 1, -1 do
			if math.max(-1, if y == x then 3 else x) ~= f0(nil, x) then
				if (if y < 1 then (if x < y then x else y) else f2(4, y)) == f1(x, f2(y, x)) then
					return f1(f1(f0(nil, x), 3), (if x == x then -2 else y) - (x - x))
				end
				y = f3(x, math.max(y % 2 == 0 and x or 0, y)) % 997
			end
			x = y % 997
			x = (x + i284) % 97
		end
		local v13, v14 = two(if (if y == y then 6 else x) < y + y then y or x else f1(y + x, f3(-1, y)))
		x = v13
		y = v14
		y = (y + i465) % 97
	end
	return if x ~= y or x ~= -3 then (if y < y then x else y) or 14 else 14
end
local function f5(x, y)
	y = x
	return 5
end
local a = 1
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
print(f3(f3(c, b), d), f5(b, f1(d, c)))
b = f5(f3(5, f4(5, 0)), 4 + (a + d)) % 997
g += a % 5
print(if c < 7 then d else T:m(d), d)
for i790, _ in T.list do
	local v17, v18 = two(a)
	d = v17
	d = v18
	c = (b + i790) % 97
end
local v19, v20 = two((if a > -2 then f1(8, a) else f2(7, d)) + f4(b, c))
a = v19
c = v20
print(f0(f4(c, d), f1(c, c)), b)
print(a, b, c, d, g, T.n, #log, log[1], log[#log])
