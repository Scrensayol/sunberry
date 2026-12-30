local function round(value, radius)
	local v1 = 10 ^ radius
	return math.floor(value * v1 + 0.5) / v1
end
local function page(p2, p3)
	local v4 = table.clone(p2)
	v4.cursor = if p3 == "" then nil else p3
	return v4
end
local function labelled(p5, label)
	return p5 .. ("."):rep(label - 1)
end
local function where()
	return game["Name"]
end
local v6 = {value = 1.23456, list = {1.05, 2.15}, cursor = "old"}
print("rounded", round(v6.value, 2))
print(round(v6.value, 3), round(v6.list[2], 1), round(v6.value * 100, 0))
print(page(v6, "").cursor, page(v6, "next").cursor)
print(labelled(tostring(#v6.list), 4))
print(pcall(function()
	return where()
end))
