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
local v6 = (if d % 2 == 0 then 1 else a) * f3(d, d)
local x = b
local v7, v8 = two(a)
x = v7
if v6 < v8 - d then
	local x2 = g
	local v9, v10 = two(5)
	x2 = v9
	local l6337 = v10
	l6337 = (if a % 2 == 0 then -1 * f0(c, b) else b) % 997
	local x3 = if a < d then (if a == c then c else -3) else c
	local v11, v12 = two(d)
	x3 = v11
	local l4080 = v12
	a = (b + 1) % 97
else
	local v13 = if a % 2 == 0 then 1 else 2 - (if d < d then a else d)
end
b = (f3(6 - c, f3(b, d)) + d) % 997
print(-3, if c ~= b then f3(d, 1) else b - d)
local l9029 = f1(c, a) - b - d
local x2 = 3
local v14, v15 = two(b)
x2 = v14
local x3 = v15
local v16, v17 = two(if c % 2 == 0 then d else l9029)
x3 = v16
d = (v17 - (b == l9029 and l9029 or 2)) % 997
local v18 = print
local x4 = b
local v19, v20 = two(d)
x4 = v19
local x5 = v20
local v21, v22 = two(c)
x5 = v21
v18(v22, a)
local x6 = if b % 2 == 0 then a else b
log[#log + 1] = 0
local l4798 = (if x6 == x6 then (if x6 % 2 == 0 then 4 else 2) else x6) * a
T.n = (T.n + c) % 11
print(b, 3)
T.n = (T.n + a) % 11
d = (if b < f3(c, c) then c elseif b % 2 == 0 then a % 2 == 0 and a or -1 else a) % 997
print(2, b % 2 == 0 and b < b and f1(a, b) or c - 2)
b = a % 997
c = f1(#T.list, d <= a and f1(b, d) or f0(d, b)) % 997
local v23 = print
local v24
local v25 = d % 2 == 0 or d % 2 == 0
if v25 then
	log[#log + 1] = 0
	v24 = if c == c then (if c % 2 == 0 then 8 else 2) else c
	v25 = v24
end
local v26 = not v25
if v26 then
	log[#log + 1] = b - b
	local v27 = not (b ~= 2 and b == b)
	if not v27 then
		local v28 = b % 2 ~= 0
		if not v28 then
			v24 = b
			v28 = false
		end
		local v29 = v28
		if v29 then
			v24 = 2
			v29 = false
		end
		v27 = v29
	end
	v26 = v27
end
if v26 then
	v24 = b
end
v23(v24, f3(d, c) - (if b % 2 == 0 then b else c))
if b == 5 then
	T.n = (T.n + b) % 11
end
local x7 = if c % 2 == 0 then a else a
local v30, v31 = two(b)
x7 = v30
local x8 = v31
local v32, v33 = two(b - d)
x8 = v32
c = v33 % 997
local v34 = print
local v35 = f1
local x9 = b
local v36, v37 = two(c)
x9 = v36
v34(v35(v37, f0(b, d)), f0(math.abs(d), if b < d then c else a))
a = (if c * 6 == f3(c, b) then a else a) % 997
local v38 = a % 2 == 0
if not v38 then
	local x10 = a
	local v39, v40 = two(a)
	x10 = v39
	v38 = v40 < f1(d, a)
end
if v38 then
	log[#log + 1] = b
end
local v41 = print
local v42 = c
log[#log + 1] = 0
v41(v42, f3(b, 2))
print(a, b, c, d, g, T.n, #log, log[1], log[#log])
