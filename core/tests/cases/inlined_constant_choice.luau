-- a helper pasted into a helper where a constant argument folds a condition or length
local function check(mode, value)
	if mode == "strict" then
		return type(value) == "number"
	end
	return value ~= nil
end
local function strip(text, prefix)
	if string.sub(text, 1, #prefix) == prefix then
		return string.sub(text, #prefix + 1)
	end
	return text
end
local function strictCheck(value)
	return check("strict", value)
end
local function looseCheck(value)
	return check("loose", value)
end
local function unhurt(text)
	return strip(text, "hurt_")
end
print(strictCheck(3), strictCheck("x"), looseCheck(nil), looseCheck(false), unhurt("hurt_you"), unhurt("safe"))
