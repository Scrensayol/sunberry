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
local v7 = 0
local v8 = "b"
local v9 = function()
	v7 += 1
	table.insert(v1, v8 .. v7)
end
v9()
v9()
local v10 = {onClear = nil, name = "b"}
print(table.concat(v1, " "))
