local v1 = {}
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
			table.insert(v1, i)
		end
	end
	continue -= 1
end
continue = true
if continue then
	for _ = 1, 9000000000 do
		table.insert(v1, "in")
		break
	end
end
local function type(typeName)
	return typeName .. "!"
end
local v2 = {continue = 1}
v2.continue += 1
local go = type("go")
table.insert(v1, go)
table.insert(v1, v2.continue)
print(table.concat(v1, " "))
