local parts = {}
local function tap(p1, tapCallback)
	table["insert"](parts, p1)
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
local function guard(_)
end
local v2 = 0
local function bump(p3)
	v2 += p3
end
local v4 = tap("l", 1) + tap("r", 2) * tap("m", 3)
local v5 = tap("p", false) and tap("q", 1) or tap("z", 2)
local v6 = {}
v6[tap("ck", "count")] = (v6.count or 0) + tap("cv", 1)
for i = -2, 12, 5 do
	print(i, clamp(i, 0, 10))
	bump(i)
end
guard(nil)
guard("yes")
local function scaled(p7)
	return clamp(p7 * 2, 1, 9)
end
if clamp(v4, 0, 5) == 5 and scaled(3) > 4 then
	print("both")
end
while not (v2 > 0) do
	v2 -= clamp(v2, 1, 7)
	if v2 % 3 == 0 then
		break
	end
end
print(v4, v5, v6.count, v2, table["concat"](parts, ","))
