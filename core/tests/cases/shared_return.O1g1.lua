local function kinds(key, p1)
	if key == "a" then
		table.insert(p1, 1)
	elseif key == "b" then
		p1 = {2}
	elseif key == "c" then
		table.insert(p1, 3)
	else
		print("other")
		table.insert(p1, 4)
	end
	return p1
end
local function early(key, p2)
	if key == "a" then
		table.insert(p2, 1)
		return p2
	end
	print("rest")
	table.insert(p2, 2)
	return p2
end
for _, v in {"a", "b", "c", "d"} do
	print(#kinds(v, {0}), #early(v, {0}))
end
