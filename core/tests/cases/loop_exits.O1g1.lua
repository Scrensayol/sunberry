local v1 = {
	get = function()
		return {[2] = {seen = true}}
	end
}
local function seen(id)
	local v2 = v1.get()[id]
	return if v2 == nil then false else v2.seen ~= nil
end
local function pick(p3)
	local v4
	for k, v in p3 do
		if v.show and not seen(v.id) then
			v4 = k
			break
		end
	end
	if v4 == nil then
		return false
	end
	local success, result = pcall(function()
		return p3[v4].id * 100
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
local function nextShown(p5, p6)
	local v7
	for i = p6 + 1, #p5 do
		if p5[i].toShow then
			v7 = i
			break
		end
	end
	if v7 ~= nil then
		return "show " .. v7 .. " " .. p5[v7].id
	end
	return "none"
end
local v8 = {{toShow = true, id = "a"}, {toShow = false, id = "b"}, {toShow = true, id = "c"}}
print(nextShown(v8, 0), nextShown(v8, 1), nextShown(v8, 3))
local function findKey(p9, p10)
	local v11
	for k2, v3 in p9 do
		if v3 == p10 then
			v11 = k2
			break
		end
	end
	if v11 ~= nil then
		return "found " .. v11
	end
	return "none"
end
print(findKey({"x", "y", "z"}, "y"), findKey({"x"}, "q"))
local function conv(p12)
	local v13 = {}
	for _, v5 in p12 do
		if typeof(v5) ~= "number" then
			v5 = tonumber(v5) or -1
		end
		table.insert(v13, v5 * 2)
	end
	return table.concat(v13, ",")
end
local function conv2(p14)
	local v15 = {}
	for i2 = 1, p14 do
		local v16 = i2
		if v16 % 2 == 0 then
			v16 *= 100
		end
		table.insert(v15, v16)
	end
	return table.concat(v15, ",")
end
print(conv({1, "2", "x", 4}), conv2(4))
local function m(p17, p18)
	local v19 = {}
	for _, v6 in p17 do
		if v6.name then
			local name = v6.name
			if p18 and p18.skip and p18.skip[name .. "*"] then
				v19[name] = "skip*"
			elseif p18 and p18.skip and p18.skip[name] then
				v19[name] = "skip"
			else
				local kind = v6.kind
				if kind == 1 then
					v19[name] = "one"
				elseif kind == 2 then
					v19[name] = "two"
				elseif kind == 3 then
					v19[name] = "three"
				end
			end
		elseif v6.kind == 9 then
			v19.schema = "s"
		end
	end
	local v20 = {}
	for k3, v9 in v19 do
		table.insert(v20, k3 .. "=" .. v9)
	end
	table.sort(v20)
	return table.concat(v20, ",")
end
local v21 = {
	{name = "a", kind = 1},
	{name = "b", kind = 2},
	{name = "c", kind = 3},
	{name = "d", kind = 4},
	{kind = 9},
	{name = "e", kind = 1},
	{name = "f", kind = 1}
}
print(m(v21, nil))
print(m(v21, {skip = {["a*"] = true, b = true}}))
print(m(v21, {}))
