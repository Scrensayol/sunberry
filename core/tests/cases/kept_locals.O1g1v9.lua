local index = {}
index.__index = index
local v1 = 0
local function find(name)
	v1 = v1 + 1
	return {name = name, Parent = {Items = {name, "b"}, size = #name}}, #name
end
function index.new(name)
	local findResult = find(name)
	local Parent = findResult.Parent
	local Items = Parent.Items
	local concatResult = table.concat(Items, ",")
	return concatResult
end
function index.measure(name)
	local v2, v3 = find(name)
	local size, v4 = v2.Parent.size, v3 * 2
	local v5
	local selectResult = select(2, find(name))
	v5 = 1
	selectResult += size
	size = math.max(size, 3)
	return selectResult + v5, size, v4
end
function index.describe(name, body)
	local v6 = name == 1
	local v7 = if v6 then "" else "s"
	local body2 = body or "none"
	if body then
		body ..= v7
	else
		body = body2
	end
	return if name > 0 then body else nil
end
function index:odd()
	local v8 = {}
	for k, v in self do
		if v % 2 == 0 then
			continue
		end
		local v9 = v * 2
		v8[#v8 + 1] = k .. "=" .. v9
	end
	if not self[1] then
		v8.empty = true
	else
		v8.empty = false
	end
	return table.concat(v8, " "), v8.empty
end
local v10 = {["max-items"] = 5, name = "shop"}
print(index.new("a"))
print(index.measure("four"))
print(index.describe(1, "item"), index.describe(2, "item"), index.describe(3), index.describe(0, "x"))
print(index.odd({1, 2, 3}))
print(index.odd({}))
print(5, "shop", v1)
