local v1 = {}
v1.__index = v1
local v2 = 0
local function find(name)
	v2 = v2 + 1
	return {name = name, Parent = {Items = {name, "b"}, size = #name}}, #name
end
function v1.new(p3)
	local Items = find(p3)
	Items = Items.Parent.Items
	local v4 = table.concat(Items, ",")
	return v4
end
function v1.measure(p5)
	local v6, v7 = find(p5)
	local size, v8 = v6.Parent.size, v7 * 2
	local v9
	local v10 = select(2, find(p5))
	v9 = 1
	v10 += size
	size = math.max(size, 3)
	return v10 + v9, size, v8
end
function v1.describe(p11, p12)
	local v13 = p11 == 1
	local v14 = if v13 then "" else "s"
	local v15 = p12 or "none"
	if p12 then
		p12 ..= v14
	else
		p12 = v15
	end
	return if p11 > 0 then p12 else nil
end
function v1:odd()
	local v16 = {}
	for k, v in self do
		if v % 2 == 0 then
			continue
		end
		local v17 = v * 2
		v16[#v16 + 1] = k .. "=" .. v17
	end
	if not self[1] then
		v16.empty = true
	else
		v16.empty = false
	end
	return table.concat(v16, " "), v16.empty
end
local v18 = {["max-items"] = 5, name = "shop"}
print(v1.new("a"))
print(v1.measure("four"))
print(v1.describe(1, "item"), v1.describe(2, "item"), v1.describe(3), v1.describe(0, "x"))
print(v1.odd({1, 2, 3}))
print(v1.odd({}))
print(5, "shop", v2)
