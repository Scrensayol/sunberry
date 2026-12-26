local function work(list, limit)
	local i = 1
	local sum = 0
	local out = {}
	while i <= #list do
		sum += list[i]
		if limit < sum then
			out[#out + 1] = sum
			sum = 0
		end
		i += 1
	end
	table.insert(out, sum)
	return table.concat(out, ",")
end
print(work({
	5,
	9,
	2,
	7,
	1
}, 10), work({}, 1))
local function f(p1, p2)
	print("start")
	print("mid", p1)
	local v3 = if p2 < p1 then p1 - p2 else p2 - p1
	print("end", v3)
	return v3
end
print(f(1, 2), f(9, 3))
local function lex(text)
	local mode = "start"
	local word = ""
	local tokens = {}
	for i2 = 1, #text do
		local c = text:sub(i2, i2)
		if mode == "start" then
			if c ~= " " then
				word = c
				mode = "word"
			end
		elseif mode == "word" then
			if c == " " then
				table.insert(tokens, word)
				mode = "start"
			else
				word ..= c
			end
		end
	end
	if mode == "word" then
		table.insert(tokens, word)
	end
	return tokens
end
print(table.concat(lex("ab c  def"), "|"))
local step = 1
local tries = 0
while step ~= 0 do
	if step == 1 then
		tries += 1
		if tries > 2 then
			step = 2
		end
	elseif step == 2 then
		print("two", tries)
		step = 0
	end
end
local found = false
local n = 0
while not found do
	n += 1
	if n * n > 50 then
		found = true
	end
end
print(n, found)
