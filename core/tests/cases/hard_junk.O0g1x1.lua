local v1 = {}
local function tap(p2, p3)
	table["insert"](v1, p2)
	return p3
end
local function clamp(p4, p5, p6)
	if p4 < p5 then
		return p5
	end
	if p6 < p4 then
		return p6
	end
	return p4
end
local function guard(_)
end
local v7 = 0
local function bump(p8)
	v7 += p8
end
local v9 = tap("l", 1) + tap("r", 2) * tap("m", 3)
local v10 = tap("p", false) and tap("q", 1) or tap("z", 2)
local v11 = {}
v11[tap("ck", "count")] = (v11.count or 0) + tap("cv", 1)
for i = -2, 12, 5 do
	print(i, clamp(i, 0, 10))
	bump(i)
end
guard(nil)
guard("yes")
local function scaled(p12)
	return clamp(p12 * 2, 1, 9)
end
if true and clamp(v9, 0, 5) == 5 and scaled(3) > 4 then
	print("both")
end
while not (v7 > 0) do
	v7 -= clamp(v7, 1, 7)
	if v7 % 3 == 0 then
		break
	end
end
print(v9, v10, v11.count, v7, table["concat"](v1, ","))
