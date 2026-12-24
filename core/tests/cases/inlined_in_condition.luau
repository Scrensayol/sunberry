local g, log, T = 0, {}, {n = 3, list = {4, 1, 7}}
local function two(a) return a, a + 1 end
function T:m(x) self.n = (self.n + 1) % 7 return x - self.n end
local function f0(x, y)
	log[#log + 1] = (y - y)
	return (if (2 ~= y and x == x) then (if x % 2 == 0 then y else 2) else (2 == 4 and x or x))
end
local function f1(x, y)
	y = (f0((y + f0(y, x)), (if 1 ~= y then (x - x) else x))) % 997
	for i332 = 1, 1, -1 do
		if (-3 <= f0(y, y) or (x < 4 or (y % 2 == 0 and x > x))) then
			if f0(y, (x * 1)) ~= (f0(x, x) - y) then
				if f0((x <= x and -2 or x), f0(0, x)) <= (if x <= 2 then y else (if y > y then x else 0)) then return (f0(f0(y, 7), 1) + y) end
			end
		elseif x == 7 then
			y = (x) % 997
		else
			if (if y <= -3 then f0(x, y) else y) > (math.abs(8) - (y + y)) then
				if 4 > ((if y > x then 1 else 8) * 3) then return x end
				if ((6 <= y and (y % 2 == 0 and x % 2 == 0)) and not x % 2 == 0) then return (((y == x or y % 2 == 0) and (y % 2 == 0 and y <= x)) and f0(f0(y, y), 6) or f0(f0(y, y), 8)) end
			end
		end
		g += y % 5
		y = (x + i332) % 97
	end
	return 1
end
local function f2(x, y)
	x, y = two(y)
	return y
end
local function f3(x, y) return (x > 2 and y or x) + g end
local a, b, c, d = 1, 2, 3, tonumber("4")
if ((if d % 2 == 0 then 1 else a) * f3(d, d)) < (f2(b, a) - d) then
	local l6337 = f2(g, 5)
	for i136 = 1, 1, -1 do
		l6337 = ((if a % 2 == 0 then (-1 * f0(c, b)) else b)) % 997
		local l4080 = f2((if a < d then (if a == c then c else -3) else c), d)
		a = (b + i136) % 97
	end
else
	local l3594 = (a % 2 == 0 and 1 or (2 - (if d > d then a else d)))
end
b = ((f3((6 - c), f3(b, d)) + d)) % 997
print(-3, (if c ~= b then f3(d, 1) else (b - d)))
local l9029 = ((f1(c, a) - b) - d)
d = ((f2(f2(3, b), (if c % 2 == 0 then d else l9029)) - (b == l9029 and l9029 or 2))) % 997
print(f2(f2(b, d), c), a)
local l4798 = (f0((if b % 2 == 0 then a else b), (if 3 == 0 then c else 4)) * a)
T.n = (T.n + c) % 11
print(b, 3)
T.n = (T.n + a) % 11
d = ((if b < f3(c, c) then c else (if b % 2 == 0 then (a % 2 == 0 and a or -1) else a))) % 997
print(2, ((b % 2 == 0 and b < b) and f1(a, b) or (c - 2)))
b = (a) % 997
c = (f1(#T.list, (d <= a and f1(b, d) or f0(d, b)))) % 997
print(((d % 2 == 0 or d % 2 == 0) and f0(c, 8) or f0(b, b)), (f3(d, c) - (if b % 2 == 0 then b else c)))
if b == 5 then
	T.n = (T.n + b) % 11
end
c = (f2(f2((if c % 2 == 0 then a else a), b), (b - d))) % 997
print(f1(f2(b, c), f0(b, d)), f0(math.abs(d), (if d > b then c else a)))
a = ((if (c * 6) == f3(c, b) then a else a)) % 997
if (a % 2 == 0 or f2(a, a) < f1(d, a)) then
	log[#log + 1] = b
end
print(c, f3(b, f0(7, 6)))
print(a, b, c, d, g, T.n, #log, log[1], log[#log])
