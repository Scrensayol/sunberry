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
local function v15(p11)
	local action = "start"
	local v12 = {}
	local v13 = ""
	for i = 1, #p11 do
		local v14 = p11:sub(i, i)
		if action == "start" then
			if v14 ~= " " then
				v13 = v14
				action = "word"
			end
		elseif action == "word" then
			if v14 == " " then
				table.insert(v12, v13)
				action = "start"
			else
				v13 ..= v14
			end
		end
	end
	if action == "word" then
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
