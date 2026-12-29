local state = {count = 0}
local function chain(kind, a, b)
	if kind == "sum" then
		local out = a + b
		print("sum", out)
		out *= 2
		print(out)
	elseif kind == "text" then
		local out = tostring(a)
		print("text", out)
		out ..= "!"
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
		return out
	elseif n < 0 then
		out = "negative"
		return out
	end
	out = "small"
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
local out = 3
print("sum", out)
out *= 2
print(out)
local out2 = tostring(1)
print("text", out2)
out2 ..= "!"
print(out2)
print("none")
print("else", "other")
guards("a")
print("b")
guards()
print("small", "big", "negative")
print(clean()(), clean(" x ")())
print(half(half(8)), (select(2, "a", "b", "c")))
