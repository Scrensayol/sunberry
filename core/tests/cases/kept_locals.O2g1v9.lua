local class = {}
class.__index = class
local v1 = 0
local function find(name)
	v1 = v1 + 1
	return {name = name, Parent = {Items = {name, "b"}, size = #name}}, #name
end
function class.new(p2)
	local findResult = find(p2)
	local Parent = findResult.Parent
	local Items = Parent.Items
	local concatResult = table.concat(Items, ",")
	return concatResult
end
function class.measure(p3)
	local v4, v5 = find(p3)
	local size, v6 = v4.Parent.size, v5 * 2
	local v7
	local selectResult = select(2, find(p3))
	v7 = 1
	selectResult += size
	size = math.max(size, 3)
	return selectResult + v7, size, v6
end
function class.describe(name, p8)
	local v9 = name == 1
	local v10 = if v9 then "" else "s"
	local v11 = p8 or "none"
	if p8 then
		p8 ..= v10
	else
		p8 = v11
	end
	return if name > 0 then p8 else nil
end
function class:odd()
	local v12 = {}
	for k, v in self do
		if v % 2 == 0 then
			continue
		end
		local v13 = v * 2
		v12[#v12 + 1] = k .. "=" .. v13
	end
	if not self[1] then
		v12.empty = true
	else
		v12.empty = false
	end
	return table.concat(v12, " "), v12.empty
end
local v14 = {["max-items"] = 5, name = "shop"}
print(class.new("a"))
print(class.measure("four"))
print(class.describe(1, "item"), class.describe(2, "item"), class.describe(3), class.describe(0, "x"))
print(class.odd({1, 2, 3}))
print(class.odd({}))
print(5, "shop", v1)
