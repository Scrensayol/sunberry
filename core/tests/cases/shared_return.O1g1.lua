local function kinds(key, list)
	if key == "a" then
		table.insert(list, 1)
	elseif key == "b" then
		list = {2}
	elseif key == "c" then
		table.insert(list, 3)
	else
		print("other")
		table.insert(list, 4)
	end
	return list
end
local function early(p1, list)
	if p1 == "a" then
		table.insert(list, 1)
		return list
	end
	print("rest")
	table.insert(list, 2)
	return list
end
for _, v in {"a", "b", "c", "d"} do
	print(#kinds(v, {0}), #early(v, {0}))
end
