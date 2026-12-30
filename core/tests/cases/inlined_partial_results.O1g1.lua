local function divmod(p1, p2)
	return p1 // p2, p1 % p2
end
local function remainder(p3, p4)
	local ok, v5 = divmod(p3, p4)
	return v5
end
print(remainder(17, 5), remainder(9, 4))
