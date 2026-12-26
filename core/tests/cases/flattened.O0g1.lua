local function work(p1, p2)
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
	table["insert"](v5, v4)
	return table["concat"](v5, ",")
end
print(work({
	5,
	9,
	2,
	7,
	1
}, 10), work({}, 1))
local function f(p6, p7)
	print("start")
	print("mid", p6)
	local v8 = if p7 < p6 then p6 - p7 else p7 - p6
	print("end", v8)
	return v8
end
print(f(1, 2), f(9, 3))
local function lex(p9)
	local v10 = "start"
	local v11 = {}
	local v12 = ""
	for i = 1, #p9 do
		local v13 = p9:sub(i, i)
		if v10 == "start" then
			if v13 ~= " " then
				v12 = v13
				v10 = "word"
			end
		elseif v10 == "word" then
			if v13 == " " then
				table["insert"](v11, v12)
				v10 = "start"
			else
				v12 ..= v13
			end
		end
	end
	if v10 == "word" then
		table["insert"](v11, v12)
	end
	return v11
end
print(table["concat"](lex("ab c  def"), "|"))
local v14 = 1
local v15 = 0
while v14 ~= 0 do
	if v14 == 1 then
		v15 += 1
		if v15 > 2 then
			v14 = 2
		end
	elseif v14 == 2 then
		print("two", v15)
		v14 = 0
	end
end
local v16 = false
local v17 = 0
while not v16 do
	v17 += 1
	if v17 * v17 > 50 then
		v16 = true
	end
end
print(v17, v16)
