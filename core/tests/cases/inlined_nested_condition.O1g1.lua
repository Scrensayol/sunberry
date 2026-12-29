local function isZero(p1)
	return p1 == 0
end
local function safeInv(p2)
	if isZero(p2) then
		return 0
	end
	return 1 / p2
end
local function invAll(p3)
	local v4 = {}
	for k, v in p3 do
		v4[k] = safeInv(v)
	end
	return v4
end
print(table.concat(invAll({2, 0, 4}), ","))
