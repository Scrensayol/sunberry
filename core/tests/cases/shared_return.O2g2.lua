local function kinds(kind, list)
	if kind == "a" then
		table.insert(list, 1)
	elseif kind == "b" then
		list = {2}
	elseif kind == "c" then
		table.insert(list, 3)
	else
		print("other")
		table.insert(list, 4)
	end
	return list
end
local function early(kind2, list2)
	if kind2 == "a" then
		table.insert(list2, 1)
		return list2
	end
	print("rest")
	table.insert(list2, 2)
	return list2
end
for _, kind3 in {"a", "b", "c", "d"} do
	local v1 = print
	local v2 = #kinds(kind3, {0})
	local list3 = {0}
	early(kind3, list3)
	v1(v2, #list3)
end
