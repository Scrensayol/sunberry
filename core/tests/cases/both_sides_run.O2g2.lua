local log = {}
local function name(kind)
	log[#log + 1] = kind
	return if kind == "none" then nil else kind
end
local source = {get = name}
local function shown(first)
	local display = name(first)
	local user = name("user")
	return display or user
end
local function known(first)
	local a = name(first)
	local b = name("last")
	return a and b
end
local print2 = print
local display = shown("display")
local display2 = name("none")
local user = name("user")
local v1 = display2 or user
local a = name("x")
local b = name("last")
local v2 = a and b
local a2 = name("none")
local b2 = name("last")
print2(display, v1, v2, a2 and b2)
local function height(size, divider, extra)
	local total = name("base") and 10
	if size then
		total += #name("size")
	end
	if not divider then
		total += #name("line")
	end
	if extra then
		total *= 2
	end
	return total
end
local print3 = print
display = height(true, nil, true)
print3(display, name("base") and 10, (name("base") and 10) + #name("size"))
print(table.concat(log, " "))
