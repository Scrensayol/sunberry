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
	elseif p8 < 0 then
		v9 = "negative"
	else
		v9 = "small"
	end
	return v9
end
local function clean(p10)
	p10 = p10 or "  nothing "
	p10 = string["gsub"](p10, "^%s+", "")
	p10 = string["gsub"](p10, "%s+$", "")
	return function()
		v1.count += #p10
		return v1.count
	end
end
local function half(p11)
	return p11 / 2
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
