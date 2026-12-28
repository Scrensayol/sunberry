-- arguments an inlined call leaves no trace of: without them the function would fail
local function negated(first, second, third)
	local a = -third
	local s = ("nil"):lower()
	return 7
end

local function compared(limit)
	local b = limit <= 3.5
	return -1
end

local function named(kind)
	local isText = kind == "text"
	return #("abc" .. (if isText then "x" else "yz"))
end

local items = { count = 2 }
local size = negated(true, items, #"--not a comment")
size //= 2
print(size, math.max(compared(math.min(0.1, 0x7F)), items.count))
print(named("text"), named("other"), named(nil))
