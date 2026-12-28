local v1 = {}
v1.__index = v1
local v2 = 0
local function find(name)
	v2 = v2 + 1
	return {name = name, Parent = {Items = {name, "b"}, size = #name}}, #name
end
function v1.new(p3)
	local v4 = find(p3)
	local Parent = v4.Parent
	local Items = Parent.Items
	local v5 = table.concat(Items, ",")
	return v5
end
function v1.measure(p6)
	local v7, v8 = find(p6)
	local size, v9 = v7.Parent.size, v8 * 2
	local v10
	local v11 = select(2, find(p6))
	v10 = 1
	v11 += size
	size = math.max(size, 3)
	return v11 + v10, size, v9
end
function v1.describe(p12, p13)
	local v14 = p12 == 1
	local v15 = if v14 then "" else "s"
	local v16 = p13 or "none"
	if p13 then
		p13 ..= v15
	else
		p13 = v16
	end
	return if p12 > 0 then p13 else nil
end
function v1:odd()
	local v17 = {}
	for k, v in self do
		if v % 2 == 0 then
			continue
		end
		local v18 = v * 2
		v17[#v17 + 1] = k .. "=" .. v18
	end
	if not self[1] then
		v17.empty = true
	else
		v17.empty = false
	end
	return table.concat(v17, " "), v17.empty
end
local v19 = {["max-items"] = 5, name = "shop"}
print(v1.new("a"))
print(v1.measure("four"))
print(v1.describe(1, "item"), v1.describe(2, "item"), v1.describe(3), v1.describe(0, "x"))
print(v1.odd({1, 2, 3}))
print(v1.odd({}))
print(5, "shop", v2)
