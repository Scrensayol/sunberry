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
local v4 = 2
local function add(p5)
	v4 += p5
	return v4
end
local v6 = v4
local v7 = function()
	return v6
end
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
print(v7(), table.concat(parts, ","), pick("a", "b", "c"))
