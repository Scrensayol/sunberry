local function counter(p1)
	local v2 = p1
	local function add(p3)
		v2 += p3
		return v2
	end
	return add, function()
		return v2
	end
end
local v4, v5 = counter(2)
for i = 1, 3 do
	v4(i)
end
local v6 = {}
for v in string.gmatch("one two three", "%a+") do
	if #v > 3 then
		v6[#v6 + 1] = string.upper(v)
	else
		v6[#v6 + 1] = v
	end
end
local function pick(...)
	return select("#", ...), (select(2, ...))
end
print(v5(), table.concat(v6, ","), pick("a", "b", "c"))
