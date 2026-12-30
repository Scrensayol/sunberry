local v1 = {count = 0}
local function chain(kind, p2, p3)
	if kind == "sum" then
		local v4 = p2 + p3
		print("sum", v4)
		v4 *= 2
		print(v4)
	elseif kind == "text" then
		local v5 = tostring(p2)
		print("text", v5)
		v5 ..= "!"
		print(v5)
	elseif kind == "none" then
		print("none")
	else
		print("else", kind)
	end
end
local function guards(key)
	if key == "a" then
		print("a")
		return
	end
	if key == "b" then
		print("b")
		return
	end
	print("neither")
end
local function pick(p6)
	local v7
	if p6 > 2 then
		v7 = "big"
		return v7
	elseif p6 < 0 then
		return "negative"
	end
	local v8 = "small"
	return v8
end
local function clean(text)
	text = text or "  nothing "
	text = string.gsub(text, "^%s+", "")
	text = string.gsub(text, "%s+$", "")
	return function()
		v1.count += #text
		return v1.count
	end
end
local function half(p9)
	return p9 / 2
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
