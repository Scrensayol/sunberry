local v1 = {
	get = function()
		return {[2] = {seen = true}}
	end
}
local function seen(id)
	local state = v1.get()[id]
	return state ~= nil and state.seen ~= nil
end
local function pick(p2)
	local v3
	for k, v in p2 do
		if v.show and not seen(v.id) then
			v3 = k
			break
		end
	end
	if v3 == nil then
		return false
	end
	local success, result = pcall(function()
		return p2[v3].id * 100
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
local function findKey(p8, p9)
	local name
	for k, v in p8 do
		if v == p9 then
			name = k
			break
		end
	end
	if name ~= nil then
		return "found " .. name
	end
	return "none"
end
print(findKey({"x", "y", "z"}, "y"), findKey({"x"}, "q"))
local function conv(p10)
	local v11 = {}
	for _, v in p10 do
		if typeof(v) ~= "number" then
			v = tonumber(v) or -1
		end
		table.insert(v11, v * 2)
	end
	return table.concat(v11, ",")
end
local function conv2(p12)
	local v13 = {}
	for i = 1, p12 do
		local v14 = i
		if v14 % 2 == 0 then
			v14 *= 100
		end
		table.insert(v13, v14)
	end
	return table.concat(v13, ",")
end
print(conv({1, "2", "x", 4}), conv2(4))
local function m(p15, p16)
	local v17 = {}
	for _, v in p15 do
		if v.name then
			local name = v.name
			if p16 and p16.skip and p16.skip[name .. "*"] then
				v17[name] = "skip*"
			elseif p16 and p16.skip and p16.skip[name] then
				v17[name] = "skip"
			else
				local kind = v.kind
				if kind == 1 then
					v17[name] = "one"
				elseif kind == 2 then
					v17[name] = "two"
				elseif kind == 3 then
					v17[name] = "three"
				end
			end
		else
			if v.kind ~= 9 then
				continue
			end
			v17.schema = "s"
		end
	end
	local v18 = {}
	for k, v in v17 do
		table.insert(v18, k .. "=" .. v)
	end
	table.sort(v18)
	return table.concat(v18, ",")
end
local v19 = {
	{name = "a", kind = 1},
	{name = "b", kind = 2},
	{name = "c", kind = 3},
	{name = "d", kind = 4},
	{kind = 9},
	{name = "e", kind = 1},
	{name = "f", kind = 1}
}
print(m(v19, nil))
print(m(v19, {skip = {["a*"] = true, b = true}}))
print(m(v19, {}))
