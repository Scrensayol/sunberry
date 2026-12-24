local g, log, T = 0, {}, {n = 3, list = {4, 1, 7}}
local function two(a) if a > 3 then return a - 1, g end return a, a + 1 end
function T:m(x) if x > self.n then return self.n end return x end
local function f0(x, y)
	g += y % 5
	return ((0 ~= 8 and y == -1) and (-3 * 8) or 0)
end
local function f1(x, y)
	if y <= f0((y - y), (-3 + y)) then
		g += y % 5
		y, y = two(f0(-1, f0(f0(6, x), f0(x, y))))
	else
		T.n = (T.n + x) % 11
	end
	local l9906 = (y % 2 == 0 and (f0(y, x) * f0(y, y)) or f0(f0(x, y), x))
	y = (l9906) % 997
	return y
end
local function f2(x, y)
	if ((x ~= y and 3 or y) == 8 or not y ~= y) then
		y = ((T.n + f0(5, 4))) % 997
	else
		if (f1(2, 7) < (8 * y) or x < (2 + -1)) then
			if ((-1 == x or 8 ~= x) and (-1 + 5) > f0(y, x)) then
				g += 1
				local l5611 = (1 > (if 6 ~= 1 then 0 else x) and f0((x > x and 4 or x), 2) or y)
			elseif ((x < x or x ~= y) and (y - x) or x) ~= (y - -2) then
				g += x % 5
			else
				x = (y) % 997
			end
		elseif x % 2 == 0 then
			y, x = two(f1(f1(f1(y, 4), f1(y, y)), T.n))
		else
			if (f0(x, x) ~= #T.list and y ~= f0(x, y)) then
				if y % 2 == 0 then return f0(f1((-3 > y and 2 or 4), f1(x, 1)), f0((6 == y and y or y), x)) end
			else
				x = (0) % 997
				local l2018 = f0((y - x), f1((4 * 5), y))
			end
		end
		x = x
	end
	y = (-2) % 997
	return (f0(y, 7) * f0(y, 0))
end
local function f3(x, y)
	y, y = two(((if y > 0 then (if x % 2 == 0 then 0 else -1) else f1(x, y)) + f1((if x < y then x else y), f0(x, 8))))
	return f1(f0(y, x), (x * x))
end
local function f4(x, y)
	for i860, _ in T.list do
		log[#log + 1] = f0(f3(y, f1(3, y)), T.n)
		T.n = (T.n + x) % 11
		x = (y + i860) % 97
	end
	for i465, _ in T.list do
		for i284 = 3, 1, -1 do
			if math.max(-1, (if y == x then 3 else x)) ~= ((2 == 5 and x % 2 == 0) and 1 or f0(y, x)) then
				if (if (3 == 8 or y < 1) then (if x < y then x else y) else f2(4, y)) == f1(x, f2(y, x)) then return f1(f1(f0(y, x), 3), ((x == x and -2 or y) - (x - x))) end
				y = (f3(x, math.max((y % 2 == 0 and x or 0), y))) % 997
			end
			x = (y) % 997
			x = (x + i284) % 97
		end
		x, y = two((if (y == y and 6 or x) < (y + y) then (5 <= 7 and y or x) else f1((y + x), f3(-1, y))))
		y = (y + i465) % 97
	end
	return ((x ~= y or x ~= -3) and (if y < y then x else y) or (8 + 6))
end
local function f5(x, y)
	y = x
	return 5
end
local a, b, c, d = 1, 2, 3, tonumber("4")
g += c % 5
d = c
print(b, d)
d = (4) % 997
d, c = two(c)
print(f3(f3(c, b), d), f5(b, f1(d, c)))
b = (f5(f3(5, f4(5, 0)), ((0 <= 6 and 4 or a) + (a + d)))) % 997
g += a % 5
print((if 7 > c then d else T:m(d)), d)
for i790, _ in T.list do
	d, d = two(a)
	a = a
	c = (b + i790) % 97
end
a, c = two(((if a > -2 then f1(8, a) else f2(7, d)) + f4(b, c)))
print(f0(f4(c, d), f1(c, c)), b)
print(a, b, c, d, g, T.n, #log, log[1], log[#log])
