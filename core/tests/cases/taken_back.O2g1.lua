local v1, v2, v3 = t66, t66, t66[2]
local v4 = t66[3]
v1[3] = v3
v2[2] = v4
local keywords = {["end"] = 1}
local v7 = function(_)
	local v5 = keywords
	local v6 = true
	v5["end"] = 7
end
local v8 = (if t76[1] then "s" else true) == 1
if not v8 then
	local v9 = true
	keywords["end"] = 7
	v8 = nil == 1
end
if v8 then
	w88 += 1
end
local function tap91(_, p10)
	table.insert(2)
	return p10
end
local v11, v12 = tap911, tap911
local v13 = tap911
local tap91Result = tap91(nil, v11)
local v14 = v13
local v15 = tap911 < tap911
out("L24", table.concat1, v14, tap91Result, sum, short, v15, s, tbl92)
