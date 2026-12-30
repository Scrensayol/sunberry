-- the compiler gives a new variable the register of one nothing reads anymore; the functions that
-- take its value tell that it isn't the old one again
local function find(name)
	return { name = name, Shared = { Focus = { name = name .. "Focus" } } }
end
local storage = find("storage")
local input = find("input")
local focus = storage.Shared.Focus
local function gained()
	return focus.name .. input.name
end
local early = input.Shared
local function first()
	return early.Focus
end
local late = find(gained())
print(gained(), first().name, late.name)
local tries = 0
local kept = {}
repeat
	local try = find("try " .. tries)
	local shared = try.Shared.Focus
	kept[#kept + 1] = function()
		return shared.name
	end
	tries += 1
	local count = tries * #shared.name
	kept[#kept + 1] = function()
		return count
	end
until count > 20
repeat
	local try = find("skip " .. tries)
	if #try.name > 7 then
		tries += 2
		continue
	end
	local shared = try.Shared.Focus
	kept[#kept + 1] = function()
		return shared.name
	end
	tries += 1
until tries > 12
for _, get in kept do
	print(get())
end
return { gained, first }
