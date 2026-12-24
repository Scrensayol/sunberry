local v1 = {}
local function name(p2)
	v1[#v1 + 1] = p2
	if p2 == "none" then
		return nil
	end
	return p2
end
local v3 = {get = name}
local function shown(p4)
	local v5 = v3.get(p4)
	local v6 = v3.get("user")
	return v5 or v6
end
local function known(p7)
	local v8 = v3.get(p7)
	local v9 = v3.get("last")
	return v8 and v9
end
print(shown("display"), shown("none"), known("x"), known("none"))
local function height(p10, p11, p12)
	local v13 = v3.get("base") and 10
	if p10 then
		v13 += #v3.get("size")
	end
	if not p11 then
		v13 += #v3.get("line")
	end
	if p12 then
		v13 *= 2
	end
	return v13
end
print(height(true, false, true), height(false, true, false), height(true, true, false))
print(table.concat(v1, " "))
