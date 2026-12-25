-- a value worked out before an if, and added to on both ways
local order = {}
local function box(name, n)
	return setmetatable({ n = n }, {
		__add = function(a, b)
			table.insert(order, name .. "+")
			return (type(a) == "table" and a.n or a) + (type(b) == "table" and b.n or b)
		end,
		__le = function(a, b)
			table.insert(order, name .. "<=")
			return (type(a) == "table" and a.n or a) <= (type(b) == "table" and b.n or b)
		end,
	})
end
local function rows(base, extra, first)
	local total = base + extra.rows
	if first <= box("z", 0) then
		total += first
	else
		total += math.min(first.n, extra.rows)
	end
	return (math.max(1, total))
end
print(rows(box("b", 4), { rows = 2 }, box("f", 0)))
print(rows(box("b", 4), { rows = 2 }, box("f", 7)))
print(table.concat(order, " "))
