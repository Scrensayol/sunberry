local parts = {}
local function name(p1)
	parts[#parts + 1] = p1
	return if p1 == "none" then nil else p1
end
local v2 = {get = name}
local function shown(p3)
	local v4 = v2.get(p3)
	local user = v2.get("user")
	return v4 or user
end
local function known(p5)
	local v6 = v2.get(p5)
	local last = v2.get("last")
	return v6 and last
end
print(shown("display"), shown("none"), known("x"), known("none"))
local function height(p7, p8, p9)
	local v10 = v2.get("base") and 10
	if p7 then
		v10 += #v2.get("size")
	end
	if not p8 then
		v10 += #v2.get("line")
	end
	if p9 then
		v10 *= 2
	end
	return v10
end
print(height(true, false, true), height(false, true, false), height(true, true, false))
print(table.concat(parts, " "))
