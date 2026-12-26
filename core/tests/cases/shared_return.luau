-- the values a function ends in returning also end its branches: those were an `else`
local function kinds(kind, list)
	if kind == "a" then
		table.insert(list, 1)
	elseif kind == "b" then
		list = { 2 }
	elseif kind == "c" then
		table.insert(list, 3)
	else
		print("other")
		table.insert(list, 4)
	end
	return list
end
local function early(kind, list)
	if kind == "a" then
		table.insert(list, 1)
		return list
	end
	print("rest")
	table.insert(list, 2)
	return list
end
for _, kind in { "a", "b", "c", "d" } do
	print(#kinds(kind, { 0 }), #early(kind, { 0 }))
end
