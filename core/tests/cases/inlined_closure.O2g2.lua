local function hasName(names, name)
	if type(names) == "table" then
		for _, n in names do
			if n == name then
				return true
			end
		end
	elseif type(names) == "string" then
		return names == name
	end
	return false
end
local function matches(schema, value)
	if schema.kind ~= value.kind or schema.name ~= nil and not hasName(schema.name, value.name) then
		return "no"
	end
	return "yes"
end
local print2 = print
local schema = {kind = 1, name = {"a", "b"}}
local value = {kind = 1, name = "b"}
local v1 = if schema.kind == value.kind and (schema.name == nil or hasName(schema.name, value.name)) then "yes"
	else "no"
local schema2 = {kind = 1, name = "x"}
local value2 = {kind = 1, name = "y"}
print2(v1, if schema2.kind == value2.kind and (schema2.name == nil or hasName(schema2.name, value2.name)) then "yes"
	else "no")
local _
