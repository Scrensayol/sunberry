local function work(p1, p2)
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
	table["insert"](v4, v3)
	return table["concat"](v4, ",")
end
print(work({
	5,
	9,
	2,
	7,
	1
}, 10), work({}, 1))
local function f(p5, p6)
	print("start")
	print("mid", p5)
	local v7 = if p6 < p5 then p5 - p6 else p6 - p5
	print("end", v7)
	return v7
end
print(f(1, 2), f(9, 3))
local function lex(p8)
	local v9 = "start"
	local v10 = {}
	local v11 = ""
	for i = 1, #p8 do
		local v12 = p8:sub(i, i)
		if v9 == "start" then
			if v12 ~= " " then
				v11 = v12
				v9 = "word"
			end
		elseif v9 == "word" then
			if v12 == " " then
				table["insert"](v10, v11)
				v9 = "start"
			else
				v11 ..= v12
			end
		end
	end
	if v9 == "word" then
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
