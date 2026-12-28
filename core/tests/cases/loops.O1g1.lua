local function find(p1, p2)
	local v3
	for k, v in p1 do
		if v == p2 then
			v3 = k
			break
		end
	end
	if v3 == nil then
		return "none"
	end
	return v3
end
print(find({1, 5, 3, 5}, 5), find({1, 2}, 9), find({}, 1))
local function first_even(p4)
	local v5
	for i = 1, p4 do
		if i % 2 == 0 and i > 3 then
			v5 = i
			return v5
		end
	end
	return v5
end
print(first_even(10), first_even(3))
local function f(p6, p7)
	local v8 = 0
	if p6 then
		for _, v in p7 do
			if v > 2 then
				v8 = v
				break
			end
		end
	else
		v8 = -1
	end
	return v8 * 10
end
print(f(true, {1, 3, 4}), f(true, {1}), f(false, {9}))
local v9 = {}
for i = 1, 4 do
	for i2 = 1, 4 do
		if i < i2 then
			break
		end
		if (i + i2) % 2 == 1 then
			continue
		end
		table.insert(v9, i * 10 + i2)
	end
	if i == 3 then
		continue
	end
	table.insert(v9, -i)
end
print(table.concat(v9, ","))
local function g(p10)
	local v11, v12 = 0, 0
	while v11 < p10 do
		v11 += 1
		if v11 % 3 == 0 then
			continue
		end
		if v12 > 20 then
			break
		end
		v12 += v11
	end
	return v11, v12
end
print(g(5), g(100))
local function h(p13)
	local v14, v15 = 0, {}
	repeat
		v14 += 1
		if v14 ~= 2 then
			table.insert(v15, v14)
		end
	until p13 <= v14
	return table.concat(v15, " ")
end
print(h(5), h(1))
local function any_neg(p16)
	for _, v in p16 do
		for _, v2 in v do
			if v2 < 0 then
				return true, v2
			end
		end
	end
	return false
end
print(any_neg({{1, 2}, {3, -4, -5}}), any_neg({{1}}))
local v17 = {}
for i = 1, 3 do
	local v18 = i * 2
	if i == 2 then
		continue
	end
	table.insert(v17, function()
		return i + v18
	end)
end
local v19 = {}
for _, v in v17 do
	table.insert(v19, v())
end
print(table.concat(v19, ","))
local function f(p20, p21)
	local v22 = 0
	for _, v in p20 do
		v22 += 1
		if v > 10 then
			if p21 then
				print("big flag", v)
				return v22
			end
			print("big", v)
			return -v22
		end
	end
	return 0
end
local function g(p23)
	for _, v in p23 do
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
print(f({1, 2, 30, 40}, true), f({1, 50}, false), f({1}, true))
g({5, 2, 1})
g({5, 6})
