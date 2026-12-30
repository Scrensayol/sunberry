local v1 = {force = false, edge = true}
local v3 = {
	get = function(_, p2)
		return {fromEdge = p2 == "edge"}
	end
}
local v4 = {}
v4.delivery = "https://delivery/"
v4.plain = "https://plain/"
local function resolveHost()
	if v1.force then
		return v4.delivery
	end
	if v1.edge then
		local edge = v3:get("edge")
		if edge and edge.fromEdge then
			return v4.delivery
		end
	end
	return v4.plain
end
local function fetchIcons(list)
	return string.format("%sicons?ids=%s", resolveHost(), table.concat(list, ","))
end
print(fetchIcons({1, 2}))
v1.edge = false
print(fetchIcons({3}))
local function hasName(name, p5)
	if type(name) == "table" then
		for _, v in name do
			if v == p5 then
				return true
			end
		end
	elseif type(name) == "string" then
		return name == p5
	end
	return false
end
local function matches(p6, p7)
	if p6.kind ~= p7.kind or p6.name ~= nil and not hasName(p6.name, p7.name) then
		return "no"
	end
	return "yes"
end
print(
	matches({kind = 1, name = {"a", "b"}}, {kind = 1, name = "b"}),
	matches({kind = 1, name = "x"}, {kind = 1, name = "y"})
)
local v8 = false
local function supported()
	if v8 then
		return v1.force
	end
	return true
end
local function enabled(p9, p10)
	return p9 and p10 and supported()
end
print(enabled(true, true), enabled(true, false))
v8 = true
print(enabled(true, true))
local function escape(name)
	if name == "" then
		return "%00"
	end
	return (name:gsub("%.", "%%2E"))
end
local function segmentFor(parent, list)
	if parent.parent ~= nil then
		for _, v in list do
			if v.node == parent then
				return v.segment
			end
		end
	end
	return escape(parent.name)
end
local function pathOf(parent, p11)
	local parts = {}
	while parent do
		table.insert(parts, 1, segmentFor(parent, p11))
		parent = parent.parent
	end
	return table.concat(parts, "/")
end
local parent = {name = ""}
local node = {name = "a.b", parent = parent}
local v12 = {name = "c", parent = node}
print(pathOf(v12, {{node = node, segment = "M"}}), pathOf(v12, {}))
local parts, v13 = {}, 0
local function pick(p14)
	local v15 = if p14 > 2 then p14 * 10 else nil
	if v15 ~= nil then
		table.insert(parts, v15)
		return
	end
	if p14 < 0 then
		v13 += 1
	end
end
local function onInput(kind, p16, p17)
	if kind == "click" then
		if not p17 then
			pick(p16)
		end
	elseif kind == "touch" then
		v13 += 100
	end
end
onInput("click", 5, false)
onInput("click", -1, false)
onInput("click", 9, true)
onInput("touch", 0, false)
print(table.concat(parts, ","), v13)
local function walk(p18)
	local parts2, v19, v20 = {}, 0, p18
	repeat
		v19 += 1
		local v21 = v20[v19]
		if v21 ~= nil and v21 ~= false then
			table.insert(parts2, v21)
		end
	until #v20 <= v19
	return table.concat(parts2, ",")
end
print(walk({1, false, 3, 4}))
