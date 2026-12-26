local function v6(p1, p2)
	local v3 = 1
	local v4 = 0
	local v5 = {}
	while v3 <= #p1 do
		v4 += p1[v3]
		if p2 < v4 then
			v5[#v5 + 1] = v4
			v4 = 0
		end
		v3 += 1
	end
	table.insert(v5, v4)
	return table.concat(v5, ",")
end
print(v6({
	5,
	9,
	2,
	7,
	1
}, 10), v6({}, 1))
local function v10(p7, p8)
	print("start")
	print("mid", p7)
	local v9 = if p8 < p7 then p7 - p8 else p8 - p7
	print("end", v9)
	return v9
end
print(v10(1, 2), v10(9, 3))
local function v16(p11)
	local v12 = "start"
	local v13 = {}
	local v14 = ""
	for i = 1, #p11 do
		local v15 = p11:sub(i, i)
		if v12 == "start" then
			if v15 ~= " " then
				v14 = v15
				v12 = "word"
			end
		elseif v12 == "word" then
			if v15 == " " then
				table.insert(v13, v14)
				v12 = "start"
			else
				v14 ..= v15
			end
		end
	end
	if v12 == "word" then
		table.insert(v13, v14)
	end
	return v13
end
print(table.concat(v16("ab c  def"), "|"))
local v17 = 1
local v18 = 0
while v17 ~= 0 do
	if v17 == 1 then
		v18 += 1
		if v18 > 2 then
			v17 = 2
		end
	elseif v17 == 2 then
		print("two", v18)
		v17 = 0
	end
end
local v19 = false
local v20 = 0
while not v19 do
	v20 += 1
	if v20 * v20 > 50 then
		v19 = true
	end
end
print(v20, v19)
