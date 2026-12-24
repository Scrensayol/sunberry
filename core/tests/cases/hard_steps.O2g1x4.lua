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
local function v7(p6)
	v5 += p6
	return v5
end
local v8 = function()
	return v5
end
v7(1)
v7(2)
v7(3)
local v9 = {}
for v in string.gmatch("one two three", "%a+") do
	if #v > 3 then
		v9[#v9 + 1] = string.upper(v)
	else
		v9[#v9 + 1] = v
	end
end
local function gmatch(...)
	return select("#", ...), (select(2, ...))
end
print(v8(), table.concat(v9, ","), gmatch("a", "b", "c"))
