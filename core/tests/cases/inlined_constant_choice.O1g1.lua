local function check(p1, value)
	if p1 == "strict" then
		return type(value) == "number"
	end
	return value ~= nil
end
local function strip(p2, p3)
	if string.sub(p2, 1, #p3) == p3 then
		return string.sub(p2, #p3 + 1)
	end
	return p2
end
local function strictCheck(p4)
	return check("strict", p4)
end
local function looseCheck(p5)
	return check("loose", p5)
end
local function unhurt(p6)
	return strip(p6, "hurt_")
end
print(strictCheck(3), strictCheck("x"), looseCheck(nil), looseCheck(false), unhurt("hurt_you"), unhurt("safe"))
