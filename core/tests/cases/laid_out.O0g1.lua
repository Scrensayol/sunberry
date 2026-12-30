local state = {count = 0}
local function chain(kind, p1, p2)
	if kind == "sum" then
		local v3 = p1 + p2
		print("sum", v3)
		v3 *= 2
		print(v3)
	elseif kind == "text" then
		local v4 = tostring(p1)
		print("text", v4)
		v4 ..= "!"
		print(v4)
	elseif kind == "none" then
		print("none")
	else
		print("else", kind)
	end
end
local function guards(p5)
	if p5 == "a" then
		print("a")
		return
	end
	if p5 == "b" then
		print("b")
		return
	end
	print("neither")
end
local function pick(p6)
	local v7
	if p6 > 2 then
		v7 = "big"
	elseif p6 < 0 then
		v7 = "negative"
	else
		v7 = "small"
	end
	return v7
end
local function clean(text)
	text = text or "  nothing "
	text = string["gsub"](text, "^%s+", "")
	text = string["gsub"](text, "%s+$", "")
	return function()
		state.count += #text
		return state.count
	end
end
local function half(p8)
	return p8 / 2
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
