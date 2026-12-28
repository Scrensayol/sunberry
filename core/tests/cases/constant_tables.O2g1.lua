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
	local v14 = days(p11, p12)
	local v15 = mode(p13)
	print(v14, v15, changed(p13), passed(p13))
end
local v16 = days(2, "week")
local closed = v2.closed
print(v16, closed, v3.high, v4.high)
v3.high = 5
touch(v4)
local v17 = days(3, "year")
local open = v2.open
print(v17, open, v3.low, v4.low)
local v18 = days(3, "year")
local closed2 = v2.closed
print(v18, closed2, v3.high, v4.high)
