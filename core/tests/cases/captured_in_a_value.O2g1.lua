local parts = {}
local function setup(p1, name)
	local v2
	local v3 = {
		onClear = if p1 then function()
				v2()
			end else nil,
		name = name
	}
	local v4 = 0
	v2 = function()
		v4 += 1
		table.insert(parts, name .. v4)
	end
	v2()
	local v5 = p1 and function()
			return v2
		end or nil
	if v3.onClear then
		v3.onClear()
	end
	if v5 then
		v5()()
	end
	return v2
end
setup(true, "a")()
local v6
local v7 = {onClear = nil, name = "b"}
local v8 = 0
local v9 = "b"
v6 = function()
	v8 += 1
	table.insert(parts, v9 .. v8)
end
v6()
v6()
print(table.concat(parts, " "))
