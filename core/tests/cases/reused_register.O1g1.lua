local function find(name)
	return {name = name, Shared = {Focus = {name = name .. "Focus"}}}
end
local storage = find("storage")
local input = find("input")
local Focus = storage.Shared.Focus
local function gained()
	return Focus.name .. input.name
end
local Shared = input.Shared
local function first()
	return Shared.Focus
end
local findResult = find(gained())
print(gained(), first().name, findResult.name)
local v1 = 0
local v2 = {}
repeat
	local findResult2 = find("try " .. v1)
	local Focus2 = findResult2.Shared.Focus
	v2[#v2 + 1] = function()
		return Focus2.name
	end
	v1 += 1
	local v3 = v1 * #Focus2.name
	v2[#v2 + 1] = function()
		return v3
	end
until v3 > 20
repeat
	local findResult2 = find("skip " .. v1)
	if #findResult2.name > 7 then
		v1 += 2
	else
		local Focus2 = findResult2.Shared.Focus
		v2[#v2 + 1] = function()
			return Focus2.name
		end
		v1 += 1
	end
until v1 > 12
for _, v in v2 do
	print(v())
end
return {gained, first}
