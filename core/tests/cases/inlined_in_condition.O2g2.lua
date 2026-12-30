local g = 0
local log = {}
local T = {n = 3, list = {4, 1, 7}}
local function two(a)
	return a, a + 1
end
function T:m(x)
	self.n = (self.n + 1) % 7
	return x - self.n
end
local function f0(x, y)
	log[#log + 1] = y - y
	return if y ~= 2 and x == x then (if x % 2 == 0 then y else 2) else x
end
local function f1(x, y)
	y = f0(y + f0(y, x), if y ~= 1 then x - x else x) % 997
	for i332 = 1, 1, -1 do
		if f0(y, y) >= -3 or x < 4 or y % 2 == 0 and x < x then
			if f0(y, x * 1) ~= f0(x, x) - y then
				local v1 = if x <= x then -2 else x
				log[#log + 1] = x - x
				if f0(v1, if x ~= 2 then x else 0) <= (if x <= 2 then y elseif y < y then x else 0) then
					log[#log + 1] = 0
					local x2 = if y == y then (if y % 2 == 0 then 7 else 2) else y
					log[#log + 1] = 0
					return (if x2 == x2 then (if x2 % 2 == 0 then 1 else 2) else x2) + y
				end
			end
		elseif x == 7 then
			y = x % 997
		elseif (if y <= -3 then f0(x, y) else y) > 8 - (y + y) then
			if 4 > (if x < y then 1 else 8) * 3 then
				return x
			end
			if y >= 6 and y % 2 == 0 and x % 2 == 0 and not x % 2 == 0 then
				local v2
				local v3 = (y == x or y % 2 == 0) and y % 2 == 0 and y <= x
				if v3 then
					local x2 = f0(y, y)
					log[#log + 1] = 0
					v2 = if x2 == x2 then (if x2 % 2 == 0 then 6 else 2) else x2
					v3 = v2
				end
				if not v3 then
					local x2 = f0(y, y)
					log[#log + 1] = 0
					if x2 == x2 then
						if x2 % 2 == 0 then
							v2 = 8
							return v2
						end
						v2 = 2
						return v2
					end
					v2 = x2
				end
				return v2
			end
		end
		g += y % 5
		y = (x + i332) % 97
	end
	return 1
end
local function f2(x, y)
	local v4, v5 = two(y)
	x = v4
	y = v5
	return y
end
local function f3(x, y)
	return (x > 2 and y or x) + g
end
local a = 1
local b = 2
local c = 3
local d = tonumber("4")
if (if d % 2 == 0 then 1 else a) * f3(d, d) < f2(b, a) - d then
	f2(g, 5)
	local l6337 = (if a % 2 == 0 then -1 * f0(c, b) else b) % 997
	f2(if a < d then (if a == c then c else -3) else c, d)
	a = (b + 1) % 97
else
	local v6 = if a % 2 == 0 then 1 else 2 - (if d < d then a else d)
end
b = (f3(6 - c, f3(b, d)) + d) % 997
print(-3, if c ~= b then f3(d, 1) else b - d)
local l9029 = f1(c, a) - b - d
f2(3, b)
local v7, v8 = two(if c % 2 == 0 then d else l9029)
local v9 = v7
d = (v8 - (b == l9029 and l9029 or 2)) % 997
local print2 = print
f2(b, d)
local v10, v11 = two(c)
local v12 = v10
print2(v11, a)
local x = if b % 2 == 0 then a else b
log[#log + 1] = 0
local l4798 = (if x == x then (if x % 2 == 0 then 4 else 2) else x) * a
T.n = (T.n + c) % 11
print(b, 3)
T.n = (T.n + a) % 11
d = (if b < f3(c, c) then c elseif b % 2 == 0 then a % 2 == 0 and a or -1 else a) % 997
print(2, b % 2 == 0 and b < b and f1(a, b) or c - 2)
b = a % 997
c = f1(#T.list, d <= a and f1(b, d) or f0(d, b)) % 997
local print3 = print
local v13
local v14 = d % 2 == 0 or d % 2 == 0
if v14 then
	log[#log + 1] = 0
	v13 = if c == c then (if c % 2 == 0 then 8 else 2) else c
	v14 = v13
end
local v15 = not v14
if v15 then
	log[#log + 1] = b - b
	local v16 = not (b ~= 2 and b == b)
	if not v16 then
		local v17 = b % 2 ~= 0
		if not v17 then
			v13 = b
			v17 = false
		end
		local v18 = v17
		if v18 then
			v13 = 2
			v18 = false
		end
		v16 = v18
	end
	v15 = v16
end
if v15 then
	v13 = b
end
print3(v13, f3(d, c) - (if b % 2 == 0 then b else c))
if b == 5 then
	T.n = (T.n + b) % 11
end
f2(if c % 2 == 0 then a else a, b)
local v19, v20 = two(b - d)
local v21 = v19
c = v20 % 997
print(f1(f2(b, c), f0(b, d)), f0(math.abs(d), if b < d then c else a))
a = (if c * 6 == f3(c, b) then a else a) % 997
if a % 2 == 0 or f2(a, a) < f1(d, a) then
	log[#log + 1] = b
end
local print4 = print
local v22 = c
log[#log + 1] = 0
print4(v22, f3(b, 2))
print(a, b, c, d, g, T.n, #log, log[1], log[#log])
