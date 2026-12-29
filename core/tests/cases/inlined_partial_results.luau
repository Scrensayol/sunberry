-- a helper returning two values where the copy only keeps the second
local function divmod(a, b)
	return a // b, a % b
end
local function remainder(a, b)
	local _, r = divmod(a, b)
	return r
end
print(remainder(17, 5), remainder(9, 4))
