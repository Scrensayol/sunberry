local function round(value, radius)
	local v1 = 10 ^ radius
	return math.floor(value * v1 + 0.5) / v1
end
local function page(state, p2)
	local state2 = table.clone(state)
	state2.cursor = if p2 == "" then nil else p2
	return state2
end
local function labelled(p3, p4)
	return p3 .. ("."):rep(p4 - 1)
end
local function where()
	return game["Name"]
end
local state = {value = 1.23456, list = {1.05, 2.15}, cursor = "old"}
print("rounded", round(state.value, 2))
print(round(state.value, 3), round(state.list[2], 1), round(state.value * 100, 0))
print(page(state, "").cursor, page(state, "next").cursor)
print(labelled(tostring(#state.list), 4))
print(pcall(function()
	return where()
end))
