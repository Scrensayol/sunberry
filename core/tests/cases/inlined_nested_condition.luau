-- a helper pasted into a loop inside a helper whose condition starts with another helper
local function isZero(x)
	return x == 0
end
local function safeInv(x)
	if isZero(x) then
		return 0
	end
	return 1 / x
end
local function invAll(list)
	local out = {}
	for i, v in list do
		out[i] = safeInv(v)
	end
	return out
end
print(table.concat(invAll({ 2, 0, 4 }), ","))
