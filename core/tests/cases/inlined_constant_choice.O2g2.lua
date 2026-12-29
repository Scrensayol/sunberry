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
	return check(nil, value)
end
local function unhurt(text)
	return strip(text, "hurt_")
end
print(true, false, false, true, "you", "safe")
