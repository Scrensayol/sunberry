local function round(value, p1)
	local v2 = 10 ^ p1
	return math.floor(value * v2 + 0.5) / v2
end
local function page(p3, p4)
	local v5 = table.clone(p3)
	v5.cursor = if p4 == "" then nil else p4
	return v5
end
local function labelled(p6, p7)
	return p6 .. ("."):rep(p7 - 1)
end
local function where()
	return game["Name"]
end
local v8 = {value = 1.23456, list = {1.05, 2.15}, cursor = "old"}
print("rounded", round(v8.value, 2))
print(round(v8.value, 3), round(v8.list[2], 1), round(v8.value * 100, 0))
print(page(v8, "").cursor, page(v8, "next").cursor)
print(labelled(tostring(#v8.list), 4))
print(pcall(function()
	return where()
end))
