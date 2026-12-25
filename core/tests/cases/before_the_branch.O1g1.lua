local v1 = {}
local function box(p2, n)
	return setmetatable({n = n}, {
		__add = function(p3, p4)
			table.insert(v1, p2 .. "+")
			return (type(p3) == "table" and p3.n or p3) + (type(p4) == "table" and p4.n or p4)
		end,
		__le = function(p5, p6)
			table.insert(v1, p2 .. "<=")
			return (type(p5) == "table" and p5.n or p5) <= (type(p6) == "table" and p6.n or p6)
		end
	})
end
local function rows(p7, p8, p9)
	local v10 = p7 + p8.rows
	if p9 <= box("z", 0) then
		v10 += p9
	else
		v10 += math.min(p9.n, p8.rows)
	end
	return (math.max(1, v10))
end
print(rows(box("b", 4), {rows = 2}, box("f", 0)))
print(rows(box("b", 4), {rows = 2}, box("f", 7)))
print(table.concat(v1, " "))
