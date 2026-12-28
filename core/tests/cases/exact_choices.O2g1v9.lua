local function tracked(p1, p2)
	print("read", p1)
	return p2
end
local function ready(p3, p4)
	local v5 = p3 ~= nil and p3.active
	local v6 = if p3 ~= nil then p3.count else nil
	local v7 = if p3 ~= nil and p4 == nil then v6 else nil
	local v8 = v6 ~= nil and v6 < (p4 or 10)
	return v5, v6, v7, v8
end
local function pick(p9, p10)
	local v11 = p9 or p10
	local v12 = p9 or p10
	local v13 = (p9 == nil or p9.count == 1) and tracked("c", p10)
	if p9 and (p9.name or p10) then
		return v11, v12, v13, p9.name or p10
	end
	local v14 = p10
	return v11, v12, v13, v14
end
local function named(p15)
	if p15 ~= "number" and p15 ~= "boolean" and p15 ~= "nil" then
		return "other"
	end
	return if p15 == "number" then true else false
end
for _, v in {false, {active = true, count = 1}, {active = false, count = 20, name = "n"}} do
	local v16 = v or nil
	print(ready(v16))
	print(ready(v16, 5))
	local v17 = v16 or "f"
	local v18 = v16 or "f"
	local v19 = (v16 == nil or v16.count == 1) and tracked("c", "f")
	local v20 = if v16 then (if v16.name then v16.name or "f" else v16.name or "f") else "f"
	local v21, v22, v23, v24 = v17, v18, v19, v20
	print(v21 == v22, v23, v24)
end
print(named("number"), named("boolean"), named("other"))
