local v1 = {}
local v2 = setmetatable({}, {
	__index = function(_, key)
		table.insert(v1, key)
		return key
	end
})
local function make(p3, buy)
	table.insert(v1, p3)
	return buy
end
local function build(p4)
	local buy
	if p4 == 1 then
		buy = {Buy = make("buy", v2.buy)}
	elseif p4 == 2 then
		buy = {
			Join = make("join", {
				text = v2.a,
				size = v2.b,
				onActivated = function()
					return v2.z
				end,
				LayoutOrder = 1
			})
		}
	else
		buy = {
			Save = make("save", {
				text = v2.c,
				size = v2.d,
				isLoading = v2.e,
				isDisabled = v2.f,
				onActivated = v2.g,
				LayoutOrder = 1
			})
		}
	end
	return make("done", buy)
end
for i = 1, 3 do
	for k, v in build(i) do
		if type(v) == "table" then
			for v3 in v do
				table.insert(v1, k .. "." .. v3)
			end
		end
	end
end
print(table.concat(v1, " "))
