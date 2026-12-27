local function hasName(names, name)
	local function inner()
		if type(names) == "table" then
			return
		end
		if type(names) == "string" then
		end
	end
	inner()
end
local function matches(schema, value)
	if not (schema.kind == value.kind and (schema.name == nil or hasName(schema.name, value.name))) then
		return "no"
	end
	return "yes"
end
print(pcall(matches, {kind = 1, name = {"a"}}, {kind = 1}))
print(pcall(matches, {kind = 1}, {kind = 1}))
print(pcall(matches, {kind = 1, name = "x"}, {kind = 2}))
print(pcall(matches, {kind = 1, name = "x"}, {kind = 1}))
