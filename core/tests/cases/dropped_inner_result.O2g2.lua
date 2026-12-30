local zero
zero = 0
local function bump()
	local v1
	v1 = 0
	local function inner(t)
		if skip then
			return
		end
		return 0
	end
	inner()
end
local print2 = print
local function inner(t)
	if skip then
		return
	end
	return 0
end
if skip and false then
end
print2(nil, bump())
if skip then
	return
end
local print3 = print
local v2 = "loop"
local function inner(t)
	if skip then
		return
	end
	return 0
end
if skip and false then
end
print3(v2, nil, bump())
