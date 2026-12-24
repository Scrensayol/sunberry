local g = 0
local T = {n = 3, list = {4, 1, 7}}
local function two(a)
	return a, a + 1
end
function T:m(x)
	self.n = (self.n + 1) % 7
	return x - self.n
end
local log = {}
local function f0(x2, y)
	log[#log + 1] = y - y
	if y ~= 2 and x2 == x2 then
		if x2 % 2 == 0 then
			return y
		end
		return 2
	end
	return x2
end
local function f1(x3, y2)
	y2 = f0(y2 + f0(y2, x3), if y2 == 1 then x3 else x3 - x3) % 997
	for i332 = 1, 1, -1 do
		if f0(y2, y2) >= -3 or x3 < 4 or y2 % 2 == 0 and x3 < x3 then
			if f0(y2, x3 * 1) ~= f0(x3, x3) - y2 then
				local v1 = if x3 <= x3 then -2 else x3
				log[#log + 1] = x3 - x3
				if f0(v1, if x3 == 2 then 0 else x3) <= (if x3 <= 2 then y2 elseif y2 < y2 then x3 else 0) then
					log[#log + 1] = 0
					local x4 = if y2 == y2 then (if y2 % 2 == 0 then 7 else 2) else y2
					log[#log + 1] = 0
					return (if x4 == x4 then (if x4 % 2 == 0 then 1 else 2) else x4) + y2
				end
			end
		elseif x3 == 7 then
			y2 = x3 % 997
		elseif (if y2 <= -3 then f0(x3, y2) else y2) > 8 - (y2 + y2) then
			if 4 > (if x3 < y2 then 1 else 8) * 3 then
				return x3
			end
			if y2 >= 6 and y2 % 2 == 0 and x3 % 2 == 0 and not x3 % 2 == 0 then
				local v2
				local v3 = (y2 == x3 or y2 % 2 == 0) and y2 % 2 == 0 and y2 <= x3
				if v3 then
					local x5 = f0(y2, y2)
					log[#log + 1] = 0
					v2 = if x5 == x5 then (if x5 % 2 == 0 then 6 else 2) else x5
					v3 = v2
				end
				if not v3 then
					local x6 = f0(y2, y2)
					log[#log + 1] = 0
					if x6 == x6 then
						if x6 % 2 == 0 then
							v2 = 8
							return v2
						end
						v2 = 2
						return v2
					end
					v2 = x6
				end
				return v2
			end
		end
		g += y2 % 5
		y2 = (x3 + i332) % 97
	end
	return 1
end
local function f2(x7, y3)
	local v4, v5 = two(y3)
	x7 = v4
	y3 = v5
	return y3
end
local function f3(x8, y4)
	return (x8 > 2 and y4 or x8) + g
end
local a2 = 1
local b = 2
local c = 3
local d = tonumber("4")
local v6 = (if d % 2 == 0 then 1 else a2) * f3(d, d)
local x9 = b
local v7, v8 = two(a2)
x9 = v7
if v6 < v8 - d then
	local x10 = g
	local v9, v10 = two(5)
	x10 = v9
	local l6337 = v10
	l6337 = (if a2 % 2 == 0 then -1 * f0(c, b) else b) % 997
	local x11 = if a2 < d and a2 ~= c then -3 else c
	local v11, v12 = two(d)
	x11 = v11
	local l4080 = v12
	a2 = (b + 1) % 97
else
	local v13 = if a2 % 2 == 0 then 1 else 2 - (if d < d then a2 else d)
end
b = (f3(6 - c, (f3(b, d))) + d) % 997
print(-3, if c == b then b - d else (if d > 2 then 1 else d) + g)
local l9029 = f1(c, a2) - b - d
local x12 = 3
local v14, v15 = two(b)
x12 = v14
local x13 = v15
local v16, v17 = two(if c % 2 == 0 then d else l9029)
x13 = v16
d = (v17 - (b == l9029 and l9029 or 2)) % 997
local v18 = print
local x14 = b
local v19, v20 = two(d)
x14 = v19
local x15 = v20
local v21, v22 = two(c)
x15 = v21
v18(v22, a2)
local x16 = if b % 2 == 0 then a2 else b
log[#log + 1] = 0
local l4798 = (if x16 == x16 then (if x16 % 2 == 0 then 4 else 2) else x16) * a2
T.n = (T.n + c) % 11
print(b, 3)
T.n = (T.n + a2) % 11
d = (if b < f3(c, c) then c elseif b % 2 == 0 then a2 % 2 == 0 and a2 or -1 else a2) % 997
print(2, b % 2 == 0 and b < b and f1(a2, b) or c - 2)
b = a2 % 997
c = f1(#T.list, d <= a2 and f1(b, d) or f0(d, b)) % 997
local v23 = print
local v24
local v25 = d % 2 == 0 or d % 2 == 0
if v25 then
	log[#log + 1] = 0
	v24 = if c == c then (if c % 2 == 0 then 8 else 2) else c
	v25 = v24
end
if not v25 then
	log[#log + 1] = b - b
	v24 = if b == 2 or not (b == b and b % 2 ~= 0) then b else 2
end
v23(v24, f3(d, c) - (if b % 2 == 0 then b else c))
if b == 5 then
	T.n = (T.n + b) % 11
end
local x17 = if c % 2 == 0 then a2 else a2
local v26, v27 = two(b)
x17 = v26
local x18 = v27
local v28, v29 = two(b - d)
x18 = v28
c = v29 % 997
local v30 = print
local v31 = f1
local x19 = b
local v32, v33 = two(c)
x19 = v32
v30(v31(v33, (f0(b, d))), (f0(math.abs(d), if b < d then c else a2)))
a2 = (if c * 6 == f3(c, b) then a2 else a2) % 997
local v34 = a2 % 2 == 0
if not v34 then
	local x20 = a2
	local v35, v36 = two(a2)
	x20 = v35
	v34 = v36 < f1(d, a2)
end
if v34 then
	log[#log + 1] = b
end
local v37 = print
local v38 = c
log[#log + 1] = 0
v37(v38, (f3(b, 2)))
print(a2, b, c, d, g, T.n, #log, log[1], log[#log])
