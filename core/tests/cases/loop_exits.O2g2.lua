local Entry = {
	get = function()
		return {[2] = {seen = true}}
	end
}
local function seen(id)
	local e = ({[2] = {seen = true}})[id]
	return if e == nil then false else e.seen ~= nil
end
local function pick(tips)
	local index
	for i, tip in tips do
		if tip.show then
			local id = tip.id
			local e = ({[2] = {seen = true}})[id]
			if not (if e == nil then false else e.seen ~= nil) then
				index = i
				break
			end
		end
	end
	if index == nil then
		return false
	end
	local ok, v = pcall(function()
		return tips[index].id * 100
	end)
	return ok, v
end
print(pick({
	{show = false, id = 1},
	{show = true, id = 2},
	{show = true, id = 3},
	{show = true, id = 4}
}))
print(pick({{show = true, id = 2}}))
local function nextShown(tips, from)
	local index
	for i = from + 1, #tips do
		if tips[i].toShow then
			index = i
			break
		end
	end
	if index ~= nil then
		return "show " .. index .. " " .. tips[index].id
	end
	return "none"
end
local tips = {{toShow = true, id = "a"}, {toShow = false, id = "b"}, {toShow = true, id = "c"}}
local v1 = print
local index
for i = 1, #tips do
	if tips[i].toShow then
		index = i
		break
	end
end
local v2 = if index == nil then "none" else "show " .. index .. " " .. tips[index].id
local index2
for i = 2, #tips do
	if tips[i].toShow then
		index2 = i
		break
	end
end
local v3 = if index2 == nil then "none" else "show " .. index2 .. " " .. tips[index2].id
local index3
for i = 4, #tips do
	if tips[i].toShow then
		index3 = i
		break
	end
end
v1(v2, v3, if index3 == nil then "none" else "show " .. index3 .. " " .. tips[index3].id)
local function findKey(t, want)
	local key
	for k, v in t do
		if v == want then
			key = k
			break
		end
	end
	if key ~= nil then
		return "found " .. key
	end
	return "none"
end
print(findKey({"x", "y", "z"}, "y"), findKey({"x"}, "q"))
local function conv(list)
	local out = {}
	for _, v in list do
		if typeof(v) ~= "number" then
			v = tonumber(v) or -1
		end
		table.insert(out, v * 2)
	end
	return table.concat(out, ",")
end
local function conv2(n)
	local out = {}
	for i = 1, n do
		local i2 = i
		if i2 % 2 == 0 then
			i2 *= 100
		end
		table.insert(out, i2)
	end
	return table.concat(out, ",")
end
print(conv({1, "2", "x", 4}), conv2(4))
local function m(items, opts)
	local res = {}
	for _, it in items do
		if it.name then
			local n = it.name
			if opts and opts.skip and opts.skip[n .. "*"] then
				res[n] = "skip*"
			elseif opts and opts.skip and opts.skip[n] then
				res[n] = "skip"
			else
				local k = it.kind
				if k == 1 then
					res[n] = "one"
				elseif k == 2 then
					res[n] = "two"
				elseif k == 3 then
					res[n] = "three"
				end
			end
		elseif it.kind == 9 then
			res.schema = "s"
		end
	end
	local keys = {}
	for k, v in res do
		table.insert(keys, k .. "=" .. v)
	end
	table.sort(keys)
	return table.concat(keys, ",")
end
local items = {
	{name = "a", kind = 1},
	{name = "b", kind = 2},
	{name = "c", kind = 3},
	{name = "d", kind = 4},
	{kind = 9},
	{name = "e", kind = 1},
	{name = "f", kind = 1}
}
print(m(items, nil))
print(m(items, {skip = {["a*"] = true, b = true}}))
print(m(items, {}))
