-- variables the source had and could have done without: where they were shows in the registers
-- and the lines, and they come back
local Shop = {}
Shop.__index = Shop
local calls = 0

local function find(name)
	calls = calls + 1
	return { name = name, Parent = { Items = { name, "b" }, size = #name } }, #name
end

function Shop.new(name)
	local folder = find(name)
	local parent = folder.Parent

	local items = parent.Items
	local result = table.concat(items, ",")

	return result
end

function Shop.measure(name)
	local folder, length = find(name)
	local width, height = folder.Parent.size, length * 2
	local total
	local extra
	total, extra = select(2, find(name)), 1
	total += width
	width = math.max(width, 3)
	return total + extra, width, height
end

function Shop.describe(count, label)
	local isOne = count == 1
	local suffix = if isOne then "" else "s"
	local shown = if label then label else "none"
	if label then
		label = label .. suffix
	else
		label = shown
	end
	return if count > 0 then label else nil
end

function Shop.odd(list)
	local out = {}
	for i, v in list do
		if v % 2 == 0 then
			continue
		end

		local double = v * 2
		out[#out + 1] = i .. "=" .. double
	end
	if not list[1] then
		out.empty = true
	else
		out.empty = false
	end
	return table.concat(out, " "), out.empty
end

local settings = {
	["max-items"] = 5,
	["name"] = "shop",
}

print(Shop.new("a"))
print(Shop.measure("four"))
print(Shop.describe(1, "item"), Shop.describe(2, "item"), Shop.describe(3), Shop.describe(0, "x"))
print(Shop.odd({ 1, 2, 3 }))
print(Shop.odd({}))
print(settings["max-items"], settings.name, calls)
