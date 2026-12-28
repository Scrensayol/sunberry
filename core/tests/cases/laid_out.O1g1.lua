local v1 = {count = 0}
local function chain(p2, p3, p4)
	if p2 == "sum" then
		local v5 = p3 + p4
		print("sum", v5)
		v5 *= 2
		print(v5)
	elseif p2 == "text" then
		local v6 = tostring(p3)
		print("text", v6)
		v6 ..= "!"
		print(v6)
	elseif p2 == "none" then
		print("none")
	else
		print("else", p2)
	end
end
local function guards(p7)
	if p7 == "a" then
		print("a")
		return
	end
	if p7 == "b" then
		print("b")
		return
	end
	print("neither")
end
local function pick(p8)
	local v9
	if p8 > 2 then
		v9 = "big"
		return v9
	elseif p8 < 0 then
		return "negative"
	end
	local v10 = "small"
	return v10
end
local function clean(p11)
	p11 = p11 or "  nothing "
	p11 = string.gsub(p11, "^%s+", "")
	p11 = string.gsub(p11, "%s+$", "")
	return function()
		v1.count += #p11
		return v1.count
	end
end
local function half(p12)
	return p12 / 2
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
