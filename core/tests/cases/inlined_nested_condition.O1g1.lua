local function isZero(value)
	return value == 0
end
local function safeInv(value)
	if isZero(value) then
		return 0
	end
	return 1 / value
end
local function invAll(list)
	local v1 = {}
	for k, v in list do
		v1[k] = safeInv(v)
	end
	return v1
end
print(table.concat(invAll({2, 0, 4}), ","))
