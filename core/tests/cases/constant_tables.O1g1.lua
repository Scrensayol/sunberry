local v1 = {week = 7, month = 30}
local v2 = {low = 1, high = 2}
local v3 = {low = 1, high = 2}
local function days(p4, p5)
	return p4 * (v1[p5] or 30)
end
local function mode(p6)
	if p6 then
		return 1
	end
	return 2
end
local function changed(p7)
	if p7 then
		return v2.high
	end
	return v2.low
end
local function passed(p8)
	if p8 then
		return v3.high
	end
	return v3.low
end
local function touch(p9)
	p9.high += 10
end
local function show(p10, p11, p12)
	local v13 = days(p10, p11)
	local v14 = mode(p12)
	print(v13, v14, changed(p12), passed(p12))
end
show(2, "week", true)
v2.high = 5
touch(v3)
show(3, "year", false)
show(3, "year", true)
local v15 = {closed = 1, open = 2}
