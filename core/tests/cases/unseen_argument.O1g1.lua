local function negated(_, _, p1)
	local v2 = -p1
	local lower = ("nil"):lower()
	return 7
end
local function compared(p3)
	local v4 = p3 <= 3.5
	return -1
end
local function named(kind)
	local isText = kind == "text"
	return #("abc" .. (if isText then "x" else "yz"))
end
local state = {count = 2}
local negatedResult = negated(true, state, 15)
negatedResult //= 2
print(negatedResult, math.max(compared(math.min(0.1, 127)), state.count))
print(named("text"), named("other"), named(nil))
