local v1 = {}
local function tap(p2, tapHandler)
	table.insert(v1, p2)
	return tapHandler
end
local function clamp(value, p3, p4)
	if value < p3 then
		return p3
	elseif p4 < value then
		return p4
	end
	return value
end
local function guard(p5)
	if not p5 then
		return
	end
	table.insert(v1, "guarded " .. tostring(p5))
end
local value = 0
local function bump(p6)
	value += p6
end
local promise = tap("l", 1) + tap("r", 2) * tap("m", 3)
local promise2 = tap("p", false) and tap("q", 1) or tap("z", 2)
local v7 = {}
v7[tap("ck", "count")] = (v7.count or 0) + tap("cv", 1)
for i = -2, 12, 5 do
	print(i, clamp(i, 0, 10))
	bump(i)
end
guard(nil)
guard("yes")
local function scaled(p8)
	return clamp(p8 * 2, 1, 9)
end
if clamp(promise, 0, 5) == 5 and scaled(3) > 4 then
	print("both")
end
while value > 0 do
	value -= clamp(value, 1, 7)
	if value % 3 == 0 then
		break
	end
end
print(promise, promise2, v7.count, value, table.concat(v1, ","))
