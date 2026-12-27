local DAYS = {week = 7, month = 30}
local MODE = {closed = 1, open = 2}
local CHANGED = {low = 1, high = 2}
local PASSED = {low = 1, high = 2}
local function days(n, unit)
	return n * (DAYS[unit] or 30)
end
local function mode(closed)
	if closed then
		return 1
	end
	return 2
end
local function changed(up)
	if up then
		return CHANGED.high
	end
	return CHANGED.low
end
local function passed(up)
	if up then
		return PASSED.high
	end
	return PASSED.low
end
local function touch(t)
	t.high += 10
end
local function show(n, unit, flag)
	local a = days(n, unit)
	local b = mode(flag)
	print(a, b, changed(flag), passed(flag))
end
local a = days(2, "week")
local b = MODE.closed
print(a, b, CHANGED.high, PASSED.high)
CHANGED.high = 5
touch(PASSED)
local a2 = days(3, "year")
local b2 = MODE.open
print(a2, b2, CHANGED.low, PASSED.low)
local a3 = days(3, "year")
local b3 = MODE.closed
print(a3, b3, CHANGED.high, PASSED.high)
