local DAYS = {week = 7, month = 30}
local MODE = {closed = 1, open = 2}
local CHANGED = {low = 1, high = 2}
local PASSED = {low = 1, high = 2}
local function days(n, unit)
	return n * (DAYS[unit] or 30)
end
local function mode(closed)
	return if closed then 1 else 2
end
local function changed(up)
	return if up then CHANGED.high else CHANGED.low
end
local function passed(up)
	return if up then PASSED.high else PASSED.low
end
local function touch(t)
	t.high += 10
end
local function show(n, unit, flag)
	local a = days(n, unit)
	local b = mode(flag)
	print(a, b, changed(flag), passed(flag))
end
show(2, "week", true)
CHANGED.high = 5
touch(PASSED)
local a = days(3, "year")
local b = mode()
print(a, b, changed(), passed())
local a2 = days(3, "year")
local b2 = mode(true)
print(a2, b2, changed(true), passed(true))
