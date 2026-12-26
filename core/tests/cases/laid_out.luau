-- how statements are laid out: an `elseif` chain and separate `if`s with a `return` compile to the
-- same code from O1 up (line info tells them apart), a variable given a new value keeps its
-- register, and a call that gives one value needs no brackets
local state = { count = 0 }

local function chain(kind, a, b)
	if kind == "sum" then
		local out = a + b
		print("sum", out)
		out = out * 2
		print(out)
	elseif kind == "text" then
		local out = tostring(a)
		print("text", out)
		out = out .. "!"
		print(out)
	elseif kind == "none" then
		print("none")
	else
		print("else", kind)
	end
end

local function guards(kind)
	if kind == "a" then
		print("a")
		return
	end
	if kind == "b" then
		print("b")
		return
	end
	print("neither")
end

local function pick(n)
	local out
	if n > 2 then
		out = "big"
	elseif n < 0 then
		out = "negative"
	else
		out = "small"
	end
	return out
end

local function clean(text)
	text = text or "  nothing "
	text = string.gsub(text, "^%s+", "")
	text = string.gsub(text, "%s+$", "")
	return function()
		state.count += #text
		return state.count
	end
end

local function half(n)
	return n / 2
end

chain("sum", 1, 2)
chain("text", 1, 2)
chain("none")
chain("other")
guards("a")
guards("b")
guards("c")
print(pick(1), pick(3), pick(-1))
print(clean()(), clean(" x ")())
print(half(half(8)), (select(2, "a", "b", "c")))
