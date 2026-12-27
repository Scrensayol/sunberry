local log = {}
local function name(kind)
	log[#log + 1] = kind
	if kind == "none" then
		return nil
	end
	return kind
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
local v1 = print
local display = name("display")
local user = name("user")
local v2 = display or user
local display2 = name("none")
local user2 = name("user")
local v3 = display2 or user2
local a = name("x")
local b = name("last")
local v4 = a and b
local a2 = name("none")
local b2 = name("last")
v1(v2, v3, v4, a2 and b2)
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
print(
	((name("base") and 10) + #name("size") + #name("line")) * 2,
	name("base") and 10,
	(name("base") and 10) + #name("size")
)
print(table.concat(log, " "))
