-- both calls run before the `or`, whatever the first one gives; written into the `or` the second
-- would be skipped
local log = {}
local function name(kind)
	log[#log + 1] = kind
	return if kind == "none" then nil else kind
end
local source = {get = name}
local function shown(first)
	local display = source.get(first)
	local user = source.get("user")
	return display or user
end
local function known(first)
	local a = source.get(first)
	local b = source.get("last")
	return a and b
end
print(shown("display"), shown("none"), known("x"), known("none"))
-- each step runs in order, and reads what the one before it left
local function height(size, divider, extra)
	local total = source.get("base") and 10
	if size then
		total += #source.get("size")
	end
	if not divider then
		total += #source.get("line")
	end
	if extra then
		total *= 2
	end
	return total
end
print(height(true, false, true), height(false, true, false), height(true, true, false))
print(table.concat(log, " "))
