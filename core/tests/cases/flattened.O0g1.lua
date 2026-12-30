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
	local action = "start"
	local v10 = {}
	local v11 = ""
	for i = 1, #p9 do
		local v12 = p9:sub(i, i)
		if action == "start" then
			if v12 ~= " " then
				v11 = v12
				action = "word"
			end
		elseif action == "word" then
			if v12 == " " then
				table["insert"](v10, v11)
				action = "start"
			else
				v11 ..= v12
			end
		end
	end
	if action == "word" then
		table["insert"](v10, v11)
	end
	return v10
end
print(table["concat"](lex("ab c  def"), "|"))
local v13 = 1
local v14 = 0
while v13 ~= 0 do
	if v13 == 1 then
		v14 += 1
		if v14 > 2 then
			v13 = 2
		end
	elseif v13 == 2 then
		print("two", v14)
		v13 = 0
	end
end
local v15 = false
local v16 = 0
while not v15 do
	v16 += 1
	if v16 * v16 > 50 then
		v15 = true
	end
end
print(v16, v15)
