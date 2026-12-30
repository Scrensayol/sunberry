local v1 = {
	get = function()
		return {[2] = {seen = true}}
	end
}
local function seen(id)
	local v2 = v1.get()[id]
	return v2 ~= nil and v2.seen ~= nil
end
local function pick(list)
	local v3
	for k, v in list do
		if v.show and not seen(v.id) then
			v3 = k
			break
		end
	end
	if v3 == nil then
		return false
	end
	local success, result = pcall(function()
		return list[v3].id * 100
	end)
	return success, result
end
print(pick({
	{show = false, id = 1},
	{show = true, id = 2},
	{show = true, id = 3},
	{show = true, id = 4}
}))
print(pick({{show = true, id = 2}}))
local function nextShown(p4, p5)
	local v6
	for i = p5 + 1, #p4 do
		if p4[i].toShow then
			v6 = i
			break
		end
	end
	if v6 ~= nil then
		return "show " .. v6 .. " " .. p4[v6].id
	end
	return "none"
end
local v7 = {{toShow = true, id = "a"}, {toShow = false, id = "b"}, {toShow = true, id = "c"}}
print(nextShown(v7, 0), nextShown(v7, 1), nextShown(v7, 3))
local function findKey(list, key)
	local v8
	for k, v in list do
		if v == key then
			v8 = k
			break
		end
	end
	if v8 ~= nil then
		return "found " .. v8
	end
	return "none"
end
print(findKey({"x", "y", "z"}, "y"), findKey({"x"}, "q"))
local function conv(list)
	local parts = {}
	for _, v in list do
		if typeof(v) ~= "number" then
			v = tonumber(v) or -1
		end
		table.insert(parts, v * 2)
	end
	return table.concat(parts, ",")
end
local function conv2(count)
	local parts = {}
	for i = 1, count do
		local v9 = i
		if v9 % 2 == 0 then
			v9 *= 100
		end
		table.insert(parts, v9)
	end
	return table.concat(parts, ",")
end
print(conv({1, "2", "x", 4}), conv2(4))
local function m(list, p10)
	local v11 = {}
	for _, v in list do
		if v.name then
			local name = v.name
			if p10 and p10.skip and p10.skip[name .. "*"] then
				v11[name] = "skip*"
			elseif p10 and p10.skip and p10.skip[name] then
				v11[name] = "skip"
			else
				local kind = v.kind
				if kind == 1 then
					v11[name] = "one"
				elseif kind == 2 then
					v11[name] = "two"
				elseif kind == 3 then
					v11[name] = "three"
				end
			end
		else
			if v.kind ~= 9 then
				continue
			end
			v11.schema = "s"
		end
	end
	local list2 = {}
	for k, v in v11 do
		table.insert(list2, k .. "=" .. v)
	end
	table.sort(list2)
	return table.concat(list2, ",")
end
local v12 = {
	{name = "a", kind = 1},
	{name = "b", kind = 2},
	{name = "c", kind = 3},
	{name = "d", kind = 4},
	{kind = 9},
	{name = "e", kind = 1},
	{name = "f", kind = 1}
}
print(m(v12, nil))
print(m(v12, {skip = {["a*"] = true, b = true}}))
print(m(v12, {}))
