-- rewritten until its control flow fits no ifs and loops (x4, x7), or its hints and captures lie
-- about what the VM does (s4)
local function counter(start)
	local n = start
	local function add(by)
		n += by
		return n
	end
	return add, function()
		return n
	end
end
local add, get = counter(2)
for i = 1, 3 do
	add(i)
end
local seen = {}
for word in string.gmatch("one two three", "%a+") do
	if #word > 3 then
		seen[#seen + 1] = string.upper(word)
	else
		seen[#seen + 1] = word
	end
end
local function pick(...)
	return select("#", ...), (select(2, ...))
end
print(get(), table.concat(seen, ","), pick("a", "b", "c"))
