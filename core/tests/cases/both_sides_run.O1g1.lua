local v1 = {}
local function name(p2)
	v1[#v1 + 1] = p2
	return if p2 == "none" then nil else p2
end
local v3 = {get = name}
local function shown(p4)
	local v5 = v3.get(p4)
	local user = v3.get("user")
	return v5 or user
end
local function known(p6)
	local v7 = v3.get(p6)
	local last = v3.get("last")
	return v7 and last
end
print(shown("display"), shown("none"), known("x"), known("none"))
local function height(p8, p9, p10)
	local v11 = v3.get("base") and 10
	if p8 then
		v11 += #v3.get("size")
	end
	if not p9 then
		v11 += #v3.get("line")
	end
	if p10 then
		v11 *= 2
	end
	return v11
end
print(height(true, false, true), height(false, true, false), height(true, true, false))
print(table.concat(v1, " "))
