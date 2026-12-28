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
local v8 = {onClear = nil, name = "b"}
local v9 = 0
local v10 = "b"
v7 = function()
	v9 += 1
	table.insert(v1, v10 .. v9)
end
v7()
v7()
print(table.concat(v1, " "))
