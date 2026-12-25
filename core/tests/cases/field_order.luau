-- table fields are worked out in the order they're written, whichever branch the table is in
local order = {}
local props = setmetatable({}, { __index = function(_, key)
	table.insert(order, key)
	return key
end })
local function make(name, t)
	table.insert(order, name)
	return t
end
local function build(kind)
	local out
	if kind == 1 then
		out = { Buy = make("buy", props.buy) }
	elseif kind == 2 then
		out = { Join = make("join", { text = props.a, size = props.b, onActivated = function() return props.z end, LayoutOrder = 1 }) }
	else
		out = { Save = make("save", { text = props.c, size = props.d, isLoading = props.e, isDisabled = props.f, onActivated = props.g, LayoutOrder = 1 }) }
	end
	return make("done", out)
end
for kind = 1, 3 do
	for name, t in build(kind) do
		if type(t) == "table" then
			for key in t do
				table.insert(order, name .. "." .. key)
			end
		end
	end
end
print(table.concat(order, " "))
