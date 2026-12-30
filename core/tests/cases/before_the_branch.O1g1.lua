local parts = {}
local function box(name, n)
	return setmetatable({n = n}, {
		__add = function(a, b)
			table.insert(parts, name .. "+")
			return (type(a) == "table" and a.n or a) + (type(b) == "table" and b.n or b)
		end,
		__le = function(a, b)
			table.insert(parts, name .. "<=")
			return (type(a) == "table" and a.n or a) <= (type(b) == "table" and b.n or b)
		end
	})
end
local function rows(p1, p2, p3)
	local v4 = p1 + p2.rows
	if p3 <= box("z", 0) then
		v4 += p3
	else
		v4 += math.min(p3.n, p2.rows)
	end
	return (math.max(1, v4))
end
print(rows(box("b", 4), {rows = 2}, box("f", 0)))
print(rows(box("b", 4), {rows = 2}, box("f", 7)))
print(table.concat(parts, " "))
