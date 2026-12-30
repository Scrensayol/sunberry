local parts = {}
local function tap(p1, tapCallback)
	table.insert(parts, p1)
	return tapCallback
end
local function clamp(value, min, max)
	if value < min then
		return min
	elseif max < value then
		return max
	end
	return value
end
local function guard(p2)
	if not p2 then
		return
	end
	table.insert(parts, "guarded " .. tostring(p2))
end
local v3 = 0
local function bump(p4)
	v3 += p4
end
local v5 = tap("l", 1) + tap("r", 2) * tap("m", 3)
local v6 = tap("p", false) and tap("q", 1) or tap("z", 2)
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
if clamp(v5, 0, 5) == 5 and scaled(3) > 4 then
	print("both")
end
while v3 > 0 do
	v3 -= clamp(v3, 1, 7)
	if v3 % 3 == 0 then
		break
	end
end
print(v5, v6, v7.count, v3, table.concat(parts, ","))
