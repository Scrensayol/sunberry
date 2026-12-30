local function tracked(p1, p2)
	print("read", p1)
	return p2
end
local function ready(p3, p4)
	local active = p3 ~= nil and p3.active
	local count = if p3 ~= nil then p3.count else nil
	local v5 = if p3 ~= nil and p4 == nil then count else nil
	local v6 = count ~= nil and count < (p4 or 10)
	return active, count, v5, v6
end
local function pick(p7, p8)
	local v9 = p7 or p8
	local v10 = p7 or p8
	local trackedResult = (p7 == nil or p7.count == 1) and tracked("c", p8)
	if p7 and (p7.name or p8) then
		return v9, v10, trackedResult, p7.name or p8
	end
	local v11 = p8
	return v9, v10, trackedResult, v11
end
local function named(kind)
	if kind ~= "number" and kind ~= "boolean" and kind ~= "nil" then
		return "other"
	end
	return if kind == "number" then true else false
end
for _, v in {false, {active = true, count = 1}, {active = false, count = 20, name = "n"}} do
	local v12 = v or nil
	print(ready(v12))
	print(ready(v12, 5))
	local v13 = v12 or "f"
	local v14 = v12 or "f"
	local trackedResult = (v12 == nil or v12.count == 1) and tracked("c", "f")
	local name = if v12 then (if v12.name then v12.name or "f" else v12.name or "f") else "f"
	local v15, v16, v17, v18 = v13, v14, trackedResult, name
	print(v15 == v16, v17, v18)
end
print(named("number"), named("boolean"), named("other"))
