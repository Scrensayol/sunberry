local function find(list, p1)
	local v2
	for k, v in list do
		if v == p1 then
			v2 = k
			break
		end
	end
	if v2 == nil then
		return "none"
	end
	return v2
end
print(find({1, 5, 3, 5}, 5), find({1, 2}, 9), find({}, 1))
local function first_even(p3)
	local v4
	for i = 1, p3 do
		if i % 2 == 0 and i > 3 then
			v4 = i
			return v4
		end
	end
	return v4
end
print(first_even(10), first_even(3))
local function f(p5, list)
	local v6 = 0
	if p5 then
		for _, v in list do
			if v > 2 then
				v6 = v
				break
			end
		end
	else
		v6 = -1
	end
	return v6 * 10
end
print(f(true, {1, 3, 4}), f(true, {1}), f(false, {9}))
local parts = {}
for i = 1, 4 do
	for i2 = 1, 4 do
		if i < i2 then
			break
		end
		if (i + i2) % 2 == 1 then
			continue
		end
		table.insert(parts, i * 10 + i2)
	end
	if i == 3 then
		continue
	end
	table.insert(parts, -i)
end
print(table.concat(parts, ","))
local function g(p7)
	local count, v8 = 0, 0
	while count < p7 do
		count += 1
		if count % 3 == 0 then
			continue
		end
		if v8 > 20 then
			break
		end
		v8 += count
	end
	return count, v8
end
print(g(5), g(100))
local function h(p9)
	local count, parts2 = 0, {}
	repeat
		count += 1
		if count ~= 2 then
			table.insert(parts2, count)
		end
	until p9 <= count
	return table.concat(parts2, " ")
end
print(h(5), h(1))
local function any_neg(list)
	for _, v in list do
		for _, v2 in v do
			if v2 < 0 then
				return true, v2
			end
		end
	end
	return false
end
print(any_neg({{1, 2}, {3, -4, -5}}), any_neg({{1}}))
local v10 = {}
for i = 1, 3 do
	local v11 = i * 2
	if i == 2 then
		continue
	end
	table.insert(v10, function()
		return i + v11
	end)
end
local parts2 = {}
for _, v in v10 do
	table.insert(parts2, v())
end
print(table.concat(parts2, ","))
local function f(list, p12)
	local count = 0
	for _, v in list do
		count += 1
		if v > 10 then
			if p12 then
				print("big flag", v)
				return count
			end
			print("big", v)
			return -count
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
print(f({1, 2, 30, 40}, true), f({1, 50}, false), f({1}, true))
g({5, 2, 1})
g({5, 6})
