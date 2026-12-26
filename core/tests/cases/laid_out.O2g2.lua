local state = {count = 0}
local function chain(kind, a, b)
	if kind == "sum" then
		local out = a + b
		print("sum", out)
		out *= 2
		print(out)
	elseif kind == "text" then
		local out2 = tostring(a)
		print("text", out2)
		out2 ..= "!"
		print(out2)
	elseif kind == "none" then
		print("none")
	else
		print("else", kind)
	end
end
local function guards(kind2)
	if kind2 == "a" then
		print("a")
		return
	end
	if kind2 == "b" then
		print("b")
		return
	end
	print("neither")
end
local function pick(n)
	local out3
	if n > 2 then
		out3 = "big"
		return out3
	elseif n < 0 then
		out3 = "negative"
		return out3
	end
	out3 = "small"
	return out3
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
local function half(n2)
	return n2 / 2
end
local out4 = 3
print("sum", out4)
out4 *= 2
print(out4)
local out5 = tostring(1)
print("text", out5)
out5 ..= "!"
print(out5)
print("none")
print("else", "other")
print("a")
print("b")
guards()
print("small", "big", "negative")
print(clean()(), clean(" x ")())
print(half(4), (select(2, "a", "b", "c")))
