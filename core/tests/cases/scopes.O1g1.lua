local function scan(p1)
	local v2, v3 = 0, {}
	local traceback = 1
	while traceback <= #p1 do
		local char = string.sub(p1, traceback, traceback)
		if char == "(" then
			v2 += 1
		elseif char == ")" then
			v2 -= 1
			if v2 < 0 then
				return "unbalanced at " .. traceback
			end
		elseif char == "x" and v2 == 0 then
			table.insert(v3, traceback)
		else
			traceback += 1
			continue
		end
		traceback += 1
	end
	if v2 ~= 0 then
		return "open"
	end
	return table.concat(v3, ",")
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
local v7 = {}
for _, v in v4 do
	table.insert(v7, v())
end
print(table.concat(v7, ","))
local function g(p8)
	local v9 = 0
	repeat
		v9 += 1
		local v10 = p8[v9]
	until v10 == nil or v10 < 0
	return v9
end
print(g({1, 2, -1, 5}), g({}))
