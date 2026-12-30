local function tracked(p1, p2)
	print("read", p1)
	return p2
end
local function ready(p3, p4)
	local active = p3 ~= nil and p3.active
	local count = if p3 ~= nil then p3.count else nil
	local count2 = if p3 ~= nil and p4 == nil then count else nil
	local v5 = count ~= nil and count < (p4 or 10)
	return active, count, count2, v5
end
local function pick(p6, p7)
	local v8 = p6 or p7
	local v9 = p6 or p7
	local trackedResult = (p6 == nil or p6.count == 1) and tracked("c", p7)
	if p6 and (p6.name or p7) then
		return v8, v9, trackedResult, p6.name or p7
	end
	local v10 = p7
	return v8, v9, trackedResult, v10
end
local function named(kind)
	if kind ~= "number" and kind ~= "boolean" and kind ~= "nil" then
		return "other"
	end
	return if kind == "number" then true else false
end
for _, v in {false, {active = true, count = 1}, {active = false, count = 20, name = "n"}} do
	local v11 = v or nil
	print(ready(v11))
	print(ready(v11, 5))
	local v12 = v11 or "f"
	local v13 = v11 or "f"
	local trackedResult = (v11 == nil or v11.count == 1) and tracked("c", "f")
	local name = if v11 then (if v11.name then v11.name or "f" else v11.name or "f") else "f"
	local v14, v15, v16, v17 = v12, v13, trackedResult, name
	print(v14 == v15, v16, v17)
end
print(named("number"), named("boolean"), named("other"))
