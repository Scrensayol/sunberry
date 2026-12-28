local function negated(_, _, p1)
	local v2 = -p1
	local v3 = ("nil"):lower()
	return 7
end
local function compared(p4)
	local v5 = p4 <= 3.5
	return -1
end
local function named(p6)
	local v7 = p6 == "text"
	return #("abc" .. (if v7 then "x" else "yz"))
end
local v8 = {count = 2}
local v9 = negated(true, v8, 15)
v9 //= 2
print(v9, math.max(compared(math.min(0.1, 127)), v8.count))
print(named("text"), named("other"), named(nil))
