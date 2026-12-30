local function v5(p1, p2)
	local i = 1
	local v3 = 0
	local v4 = {}
	while i <= #p1 do
		v3 += p1[i]
		if p2 < v3 then
			v4[#v4 + 1] = v3
			v3 = 0
		end
		i += 1
	end
	table.insert(v4, v3)
	return table.concat(v4, ",")
end
print(v5({
	5,
	9,
	2,
	7,
	1
}, 10), v5({}, 1))
local function v9(p6, p7)
	print("start")
	print("mid", p6)
	local v8 = if p7 < p6 then p6 - p7 else p7 - p6
	print("end", v8)
	return v8
end
print(v9(1, 2), v9(9, 3))
local function v15(p10)
	local v11 = "start"
	local v12 = {}
	local v13 = ""
	for i = 1, #p10 do
		local v14 = p10:sub(i, i)
		if v11 == "start" then
			if v14 ~= " " then
				v13 = v14
				v11 = "word"
			end
		elseif v11 == "word" then
			if v14 == " " then
				table.insert(v12, v13)
				v11 = "start"
			else
				v13 ..= v14
			end
		end
	end
	if v11 == "word" then
		table.insert(v12, v13)
	end
	return v12
end
print(table.concat(v15("ab c  def"), "|"))
local v16 = 1
local v17 = 0
while v16 ~= 0 do
	if v16 == 1 then
		v17 += 1
		if v17 > 2 then
			v16 = 2
		end
	elseif v16 == 2 then
		print("two", v17)
		v16 = 0
	end
end
local v18 = false
local v19 = 0
while not v18 do
	v19 += 1
	if v19 * v19 > 50 then
		v18 = true
	end
end
print(v19, v18)
