local function find(t, x)
	local found
	for i, v in t do
		if v == x then
			found = i
			break
		end
	end
	if found == nil then
		return "none"
	end
	return found
end
print(find({1, 5, 3, 5}, 5), find({1, 2}, 9), find({}, 1))
local function first_even(n)
	local r
	for i = 1, n do
		if i % 2 == 0 and i > 3 then
			r = i
			return r
		end
	end
	return r
end
print(first_even(10), nil)
local function f(a, t)
	local hit = 0
	if a then
		for _, v in t do
			if v > 2 then
				hit = v
				break
			end
		end
	else
		hit = -1
	end
	return hit * 10
end
local print2 = print
local v1 = f(true, {1, 3, 4})
local v2 = f(true, {1})
local v3 = {9}
print2(v1, v2, f())
local out = {}
for i = 1, 4 do
	for j = 1, 4 do
		if i < j then
			break
		end
		if (i + j) % 2 == 1 then
			continue
		end
		table.insert(out, i * 10 + j)
	end
	if i == 3 then
		continue
	end
	table.insert(out, -i)
end
print(table.concat(out, ","))
local function g(n)
	local i = 0
	local s = 0
	while i < n do
		i += 1
		if i % 3 == 0 then
			continue
		end
		if s > 20 then
			break
		end
		s += i
	end
	return i, s
end
print(g(5), g(100))
local function h(n)
	local i = 0
	local acc = {}
	repeat
		i += 1
		if i ~= 2 then
			table.insert(acc, i)
		end
	until n <= i
	return table.concat(acc, " ")
end
print(h(5), h(1))
local function any_neg(t)
	for _, row in t do
		for _2, v in row do
			if v < 0 then
				return true, v
			end
		end
	end
	return false
end
print(any_neg({{1, 2}, {3, -4, -5}}), any_neg({{1}}))
local fs = {}
for i = 1, 3 do
	local j = i * 2
	if i == 2 then
		continue
	end
	table.insert(fs, function()
		return i + j
	end)
end
local r = {}
for _, f2 in fs do
	table.insert(r, f2())
end
print(table.concat(r, ","))
local function f(list, flag)
	local n = 0
	for _, v in list do
		n += 1
		if v > 10 then
			if flag then
				print("big flag", v)
				return n
			end
			print("big", v)
			return -n
		end
	end
	return 0
end
local function g(list)
	for _, v in list do
		if v == 1 then
			print("one")
			return
		elseif v == 2 then
			print("two")
			return
		end
		print("other", v)
	end
	print("end")
end
local print3 = print
local list = {1, 2, 30, 40}
local n = 0
local v4 = false
local v5
for _, v in list do
	n += 1
	if v > 10 then
		print("big flag", v)
		v5 = n
		v4 = true
		break
	end
end
if not v4 then
	v5 = 0
end
local v6 = f({1, 50})
local list2 = {1}
local n2 = 0
local v7 = false
local v8
for _, v in list2 do
	n2 += 1
	if v > 10 then
		print("big flag", v)
		v8 = n2
		v7 = true
		break
	end
end
if not v7 then
	v8 = 0
end
print3(v5, v6, v8)
g({5, 2, 1})
g({5, 6})
