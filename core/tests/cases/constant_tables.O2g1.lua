local v1 = {week = 7, month = 30}
local v2 = {closed = 1, open = 2}
local v3 = {low = 1, high = 2}
local v4 = {low = 1, high = 2}
local function days(p5, p6)
	return p5 * (v1[p6] or 30)
end
local function mode(p7)
	return if p7 then 1 else 2
end
local function changed(p8)
	return if p8 then v3.high else v3.low
end
local function passed(p9)
	return if p9 then v4.high else v4.low
end
local function touch(p10)
	p10.high += 10
end
local function show(p11, p12, p13)
	local daysResult = days(p11, p12)
	local modeResult = mode(p13)
	print(daysResult, modeResult, changed(p13), passed(p13))
end
show(2, "week", true)
v3.high = 5
touch(v4)
local daysResult = days(3, "year")
local open = v2.open
print(daysResult, open, changed(), passed())
local daysResult2 = days(3, "year")
local closed = v2.closed
print(daysResult2, closed, changed(true), passed(true))
