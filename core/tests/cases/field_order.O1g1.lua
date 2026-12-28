local v1 = {}
local v3 = setmetatable({}, {
	__index = function(_, p2)
		table.insert(v1, p2)
		return p2
	end
})
local function make(p4, buy)
	table.insert(v1, p4)
	return buy
end
local function build(p5)
	local v6
	if p5 == 1 then
		v6 = {Buy = make("buy", v3.buy)}
	elseif p5 == 2 then
		v6 = {
			Join = make("join", {
				text = v3.a,
				size = v3.b,
				onActivated = function()
					return v3.z
				end,
				LayoutOrder = 1
			})
		}
	else
		v6 = {
			Save = make("save", {
				text = v3.c,
				size = v3.d,
				isLoading = v3.e,
				isDisabled = v3.f,
				onActivated = v3.g,
				LayoutOrder = 1
			})
		}
	end
	return make("done", v6)
end
for i = 1, 3 do
	for k, v in build(i) do
		if type(v) == "table" then
			for v2 in v do
				table.insert(v1, k .. "." .. v2)
			end
		end
	end
end
print(table.concat(v1, " "))
