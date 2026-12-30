local v1 = {force = false, edge = true}
local v2 = {
	get = function(_, key)
		return {fromEdge = key == "edge"}
	end
}
local v3 = {}
v3.delivery = "https://delivery/"
v3.plain = "https://plain/"
local function resolveHost()
	if v1.force then
		return v3.delivery
	end
	if v1.edge then
		local edge = v2:get("edge")
		if edge and edge.fromEdge then
			return v3.delivery
		end
	end
	return v3.plain
end
local function fetchIcons(p4)
	return string.format("%sicons?ids=%s", resolveHost(), table.concat(p4, ","))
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
local function segmentFor(parent, p11)
	if parent.parent ~= nil then
		for _, v in p11 do
			if v.node == parent then
				return v.segment
			end
		end
	end
	return escape(parent.name)
end
local function pathOf(parent, p12)
	local v13 = {}
	while parent do
		table.insert(v13, 1, segmentFor(parent, p12))
		parent = parent.parent
	end
	return table.concat(v13, "/")
end
local parent = {name = ""}
local node = {name = "a.b", parent = parent}
local parent2 = {name = "c", parent = node}
print(pathOf(parent2, {{node = node, segment = "M"}}), pathOf(parent2, {}))
local v14, v15 = {}, 0
local function pick(p16)
	local v17 = if p16 > 2 then p16 * 10 else nil
	if v17 ~= nil then
		table.insert(v14, v17)
		return
	end
	if p16 < 0 then
		v15 += 1
	end
end
local function onInput(input, p18, p19)
	if input == "click" then
		if not p19 then
			pick(p18)
		end
	elseif input == "touch" then
		v15 += 100
	end
end
onInput("click", 5, false)
onInput("click", -1, false)
onInput("click", 9, true)
onInput("touch", 0, false)
print(table.concat(v14, ","), v15)
local function walk(p20)
	local v21, v22, v23 = {}, 0, p20
	repeat
		v22 += 1
		local v24 = v23[v22]
		if v24 ~= nil and v24 ~= false then
			table.insert(v21, v24)
		end
	until #v23 <= v22
	return table.concat(v21, ",")
end
print(walk({1, false, 3, 4}))
