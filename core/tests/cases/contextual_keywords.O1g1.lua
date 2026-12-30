local parts = {}
while continue do
	for _ = 1, 9000000000 do
	end
end
while continue do
	for _ = 1, 9000000000 do
		break
	end
	break
end
continue = 3
while continue > 0 do
	for i = 1, 3 do
		if i == 2 then
			continue
		end
		table.insert(parts, i)
	end
	continue -= 1
end
continue = true
while continue do
	for _ = 1, 9000000000 do
		table.insert(parts, "in")
		break
	end
	break
end
local function type(typeName)
	return typeName .. "!"
end
local v1 = {continue = 1}
v1.continue += 1
local go = type("go")
table.insert(parts, go)
table.insert(parts, v1.continue)
print(table.concat(parts, " "))
