local function v4(p1)
	local v2 = p1
	return function(p3)
		v2 += p3
		return v2
	end, function()
		return v2
	end
end
local v5 = 2
local function v3(p6)
	v5 += p6
	return v5
end
local v7 = function()
	return v5
end
v3(1)
v3(2)
v3(3)
local parts = {}
for v in string.gmatch("one two three", "%a+") do
	if #v > 3 then
		parts[#parts + 1] = string.upper(v)
	else
		parts[#parts + 1] = v
	end
end
local function k(...)
	return select("#", ...), (select(2, ...))
end
print(v7(), table.concat(parts, ","), k("a", "b", "c"))
