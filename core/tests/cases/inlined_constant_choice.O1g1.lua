local function check(p1, p2)
	if p1 == "strict" then
		return type(p2) == "number"
	end
	return p2 ~= nil
end
local function strip(p3, p4)
	if string.sub(p3, 1, #p4) == p4 then
		return string.sub(p3, #p4 + 1)
	end
	return p3
end
local function strictCheck(p5)
	return check("strict", p5)
end
local function looseCheck(p6)
	return check("loose", p6)
end
local function unhurt(p7)
	return strip(p7, "hurt_")
end
print(strictCheck(3), strictCheck("x"), looseCheck(nil), looseCheck(false), unhurt("hurt_you"), unhurt("safe"))
