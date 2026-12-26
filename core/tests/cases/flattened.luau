-- flattened control flow: a number says which block runs next, and every block sets it before going
-- back to the loop. Where each jump is known the blocks go straight to each other; code that really
-- picks its next step as it runs (the lexer, the retries) keeps its loop
local function work(list, limit)
	local state, i, sum, out = 1, 1, 0, {}
	while true do
		if state == 1 then
			if i <= #list then state = 2 else state = 5 end
		elseif state == 2 then
			sum = sum + list[i]
			if sum > limit then state = 3 else state = 4 end
		elseif state == 3 then
			out[#out + 1] = sum
			sum = 0
			state = 4
		elseif state == 4 then
			i = i + 1
			state = 1
		elseif state == 5 then
			table.insert(out, sum)
			state = 6
		else
			break
		end
	end
	return table.concat(out, ",")
end
print(work({ 5, 9, 2, 7, 1 }, 10), work({}, 1))
local function f(a, b)
	local s = 7
	local r
	repeat
		if s < 5 then
			if s < 3 then
				if s == 1 then
					r = a - b
					s = 9
				else
					r = b - a
					s = 9
				end
			else
				print("mid", a)
				if a > b then s = 1 else s = 2 end
			end
		elseif s == 7 then
			print("start")
			s = 4
		elseif s == 9 then
			print("end", r)
			s = 12
		else
			print("junk")
			s = 1
		end
	until s == 12
	return r
end
print(f(1, 2), f(9, 3))
local function lex(text)
	local mode = "start"
	local tokens, word = {}, ""
	for i = 1, #text do
		local c = text:sub(i, i)
		if mode == "start" then
			if c ~= " " then word = c mode = "word" end
		elseif mode == "word" then
			if c == " " then table.insert(tokens, word) mode = "start" else word = word .. c end
		end
	end
	if mode == "word" then table.insert(tokens, word) end
	return tokens
end
print(table.concat(lex("ab c  def"), "|"))
local step, tries = 1, 0
while step ~= 0 do
	if step == 1 then
		tries = tries + 1
		if tries > 2 then step = 2 end
	elseif step == 2 then
		print("two", tries)
		step = 0
	end
end
local found = false
local n = 0
while not found do
	n = n + 1
	if n * n > 50 then found = true end
end
print(n, found)
