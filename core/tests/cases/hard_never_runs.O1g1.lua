local v1 = 123457789.125
local v2
local v3 = {[-1] = string.format("%s|%g", "a", v1) .. "0x1F", [1] = math.floor(5e-324) ~= 1}
v2 = not not v3[1]
v1 = math.clamp(math.clamp(-0 * v1, -4, 4), -4, 4)
local v4 = 65536 * select("#", ...)
for _ = 4, 0, -1 do
	local v5 = "s"
	local rawequalResult = rawequal(true, false)
	a11 = v5
	v3[1] = rawequalResult
end
if math.clamp(-1e300, -4, 4) >= (0 / 0) then
	local v6 = {[1e300] = string.len("a"), ["1abc"] = 10000000000, name = "[["}
end
out("L1", v4, a11, v3, v2, nil, v1)
local v7 = out
local v8 = "L4"
local v9
v9 = math.sign(-1)
v7(v8, -v9 ^ 3)
local v10 = `v={false}{-(0 / 0)}` == tostring(123456789.125)
local v11 = 0
while v11 < 3 and false do
	v11 += 1
end
local v12 = not not (select("#", ...) < select("#", ...))
out("L5", v11)
local function f39(_, _, _)
	return false
end
out("L6", v11)
v11 = {}
v11[1] = tostring(false)
v11[2] = ""
local v13 = tostring(string.len(v11[1]))
local v14 = select("#", ...) <= 4294967296
local function f65()
	return tostring("-3.5" < "{braces}"), 1 + math.ceil(100)
end
out("L12", v14, false, v11)
local function va67(...)
	local argCount = select("#", ...)
	local args = table.pack(...)
	local indexA, v15 = ...
	return argCount, args.n, indexA, v15, select(-1, ...)
end
local function fwd68(...)
	return va67(...)
end
local function tail69(...)
	return ...
end
out("L13", va67(1, nil, 3, nil))
out("L14", fwd68("a"), tail69(1, 2), tail69(3))
out("L15", tail69(1, 2), {tail69(1, 2, 3)}, {tail69(1, 2), 9}, select(2, "a", "b", "c"))
out("L16", #{...}, select("#", ...), {n = select("#", tail69())})
out("L17", -5)
local v16 = tonumber("1e3") + 4294967296
out("L18", v16, math.clamp(v16, -4, 4) == math.huge, "10", v16)
for _ = 3, 1 do
	out(
		"L19",
		(string.rep("end", 0) .. tostring(v16)) .. string.format("%s|%g", "{braces}a]]b", 0.30000000000000004),
		not (v16 > 1),
		math.max(0, math.min(select("#", ...), math.max(v16, v16)))
	)
	break
end
local v17 = tonumber("-3.5")
for _, _ in {} do
	local v18 = ("\000nul"):sub(2, -1)
end
local count = 0
while count < 4 and false do
	count += 1
	local v19 = math.floor(5e-324)
end
out("L27", count)
