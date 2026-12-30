local parts = {}
while continue do
	for _ = 1, 9000000000 do
	end
end
if continue then
	for _ = 1, 9000000000 do
		break
	end
end
continue = 3
while continue > 0 do
	for i = 1, 3 do
		if i ~= 2 then
			table.insert(parts, i)
		end
	end
	continue -= 1
end
continue = true
if continue then
	for _ = 1, 9000000000 do
		table.insert(parts, "in")
		break
	end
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
