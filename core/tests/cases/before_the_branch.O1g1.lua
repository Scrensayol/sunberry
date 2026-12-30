local v1 = {}
local function box(parent, n)
	return setmetatable({n = n}, {
		__add = function(a, b)
			table.insert(v1, parent .. "+")
			return (type(a) == "table" and a.n or a) + (type(b) == "table" and b.n or b)
		end,
		__le = function(a, b)
			table.insert(v1, parent .. "<=")
			return (type(a) == "table" and a.n or a) <= (type(b) == "table" and b.n or b)
		end
	})
end
local function rows(p2, p3, p4)
	local v5 = p2 + p3.rows
	if p4 <= box("z", 0) then
		v5 += p4
	else
		v5 += math.min(p4.n, p3.rows)
	end
	return (math.max(1, v5))
end
print(rows(box("b", 4), {rows = 2}, box("f", 0)))
print(rows(box("b", 4), {rows = 2}, box("f", 7)))
print(table.concat(v1, " "))
