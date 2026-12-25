local order = {}
local props = setmetatable({}, {
	__index = function(_, key)
		table.insert(order, key)
		return key
	end
})
local function make(name, t)
	table.insert(order, name)
	return t
end
local function build(kind)
	local out
	out = if kind == 1 then {Buy = make("buy", props.buy)} elseif kind == 2 then {
			Join = make("join", {
				text = props.a,
				size = props.b,
				onActivated = function()
					return props.z
				end,
				LayoutOrder = 1
			})
		} else {
			Save = make("save", {
				text = props.c,
				size = props.d,
				isLoading = props.e,
				isDisabled = props.f,
				onActivated = props.g,
				LayoutOrder = 1
			})
		}
	return (make("done", out))
end
for kind2 = 1, 3 do
	for name2, t2 in build(kind2) do
		if type(t2) == "table" then
			for key2 in t2 do
				table.insert(order, name2 .. "." .. key2)
			end
		end
	end
end
print(table.concat(order, " "))
