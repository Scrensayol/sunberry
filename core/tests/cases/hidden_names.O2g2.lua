local function made(x)
	return debug.info(1, "n") .. x
end
local function outer()
	local function made(x)
		return debug.info(1, "n") .. x * 3
	end
	if debug.info(1, "n") .. 3 then
		local function made(x)
			return debug.info(1, "n") .. x * 4
		end
		return debug.info(1, "n") .. 8
	end
	return debug.info(1, "n") .. 9
end
local function both()
	local first = made(1)
	local function made(x)
		return x + 5
	end
	return first, 11
end
local function last(limit)
	local function done(x)
		return limit < x
	end
	local n = 0
	repeat
		n += 1
		local function step()
			return n * 2
		end
	until done(step())
	return n, debug.info(done, "n")
end
local v1 = print
local v2 = made(1)
local v3 = outer()
local first = made(1)
local function made(x)
	return x + 5
end
local v4 = first
local v5 = 11
v1(v2, v3, v4, last(5))
