local function kinds(p1, p2)
	if p1 == "a" then
		table.insert(p2, 1)
	elseif p1 == "b" then
		p2 = {2}
	elseif p1 == "c" then
		table.insert(p2, 3)
	else
		print("other")
		table.insert(p2, 4)
	end
	return p2
end
local function early(p3, p4)
	if p3 == "a" then
		table.insert(p4, 1)
		return p4
	end
	print("rest")
	table.insert(p4, 2)
	return p4
end
for _, v in {"a", "b", "c", "d"} do
	print(#kinds(v, {0}), #early(v, {0}))
end
