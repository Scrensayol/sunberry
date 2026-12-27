local order = {}
local function box(name, n)
	return setmetatable({n = n}, {
		__add = function(a, b)
			table.insert(order, name .. "+")
			return (type(a) == "table" and a.n or a) + (type(b) == "table" and b.n or b)
		end,
		__le = function(a, b)
			table.insert(order, name .. "<=")
			return (type(a) == "table" and a.n or a) <= (type(b) == "table" and b.n or b)
		end
	})
end
local function rows(base, extra, first)
	local total = base + extra.rows
	local v1 = box("z", 0)
	total = if first <= v1 then total + first else total + math.min(first.n, extra.rows)
	return math.max(1, total)
end
print(rows(box("b", 4), {rows = 2}, box("f", 0)))
print(rows(box("b", 4), {rows = 2}, box("f", 7)))
print(table.concat(order, " "))
