-- inlined calls whose constant arguments were folded into other constants
local function round(n, places)
	local scale = 10 ^ places
	return math.floor(n * scale + 0.5) / scale
end

local function page(params, cursor)
	local copy = table.clone(params)
	copy.cursor = if cursor == "" then nil else cursor
	return copy
end

local function labelled(text, width)
	return text .. ("."):rep(width - 1)
end

local function where()
	return game.Name
end

local source = { value = 1.23456, list = { 1.05, 2.15 }, cursor = "old" }
print("rounded", round(source.value, 2))
print(round(source.value, 3), round(source.list[2], 1), round(source.value * 100, 0))
print(page(source, "").cursor, page(source, "next").cursor)
print(labelled(tostring(#source.list), 4))
print(pcall(function()
	return where()
end))
