local parts = {}
local v1 = setmetatable({}, {
	__index = function(_, k)
		table.insert(parts, k)
		return k
	end
})
local function make(p2, buy)
	table.insert(parts, p2)
	return buy
end
local function build(p3)
	local v4
	if p3 == 1 then
		v4 = {Buy = make("buy", v1.buy)}
	elseif p3 == 2 then
		v4 = {
			Join = make("join", {
				text = v1.a,
				size = v1.b,
				onActivated = function()
					return v1.z
				end,
				LayoutOrder = 1
			})
		}
	else
		v4 = {
			Save = make("save", {
				text = v1.c,
				size = v1.d,
				isLoading = v1.e,
				isDisabled = v1.f,
				onActivated = v1.g,
				LayoutOrder = 1
			})
		}
	end
	return make("done", v4)
end
for i = 1, 3 do
	for k, v in build(i) do
		if type(v) == "table" then
			for v2 in v do
				table.insert(parts, k .. "." .. v2)
			end
		end
	end
end
print(table.concat(parts, " "))
