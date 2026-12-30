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
local add, v4 = counter(2)
for i = 1, 3 do
	add(i)
end
local parts = {}
for v in string.gmatch("one two three", "%a+") do
	if #v > 3 then
		parts[#parts + 1] = string.upper(v)
	else
		parts[#parts + 1] = v
	end
end
local function pick(...)
	return select("#", ...), (select(2, ...))
end
print(v4(), table.concat(parts, ","), pick("a", "b", "c"))
