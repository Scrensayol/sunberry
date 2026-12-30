local function scan(p1)
	local v2, parts = 0, {}
	local index = 1
	while index <= #p1 do
		local v3 = string.sub(p1, index, index)
		if v3 == "(" then
			v2 += 1
		elseif v3 == ")" then
			v2 -= 1
			if v2 < 0 then
				return "unbalanced at " .. index
			end
		elseif v3 == "x" and v2 == 0 then
			table.insert(parts, index)
		else
			index += 1
			continue
		end
		index += 1
	end
	if v2 ~= 0 then
		return "open"
	end
	return table.concat(parts, ",")
end
print(scan("x(x)x"), scan("(()"), scan("())x"), scan(""))
local v4 = {}
local v5 = 0
repeat
	v5 += 1
	local v6 = v5 * 3
	table.insert(v4, function()
		return v6
	end)
until v6 > 10
local parts = {}
for _, v in v4 do
	table.insert(parts, v())
end
print(table.concat(parts, ","))
local function g(p7)
	local count = 0
	repeat
		count += 1
		local v8 = p7[count]
	until v8 == nil or v8 < 0
	return count
end
print(g({1, 2, -1, 5}), g({}))
