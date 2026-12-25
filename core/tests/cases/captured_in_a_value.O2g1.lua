local v1 = {}
local function setup(p2, name)
	local v3
	local v4 = {
		onClear = if p2 then function()
				v3()
			end else nil,
		name = name
	}
	local v5 = 0
	v3 = function()
		v5 += 1
		table.insert(v1, name .. v5)
	end
	v3()
	local v6 = p2 and function()
			return v3
		end or nil
	if v4.onClear then
		v4.onClear()
	end
	if v6 then
		v6()()
	end
	return v3
end
setup(true, "a")()
local v7
local v8 = 0
local v9 = "b"
local v10 = function()
	v8 += 1
	table.insert(v1, v9 .. v8)
end
v10()
v10()
local v11 = {onClear = nil, name = "b"}
print(table.concat(v1, " "))
