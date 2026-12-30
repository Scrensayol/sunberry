local function made(x)
	return debug.info(1, "n") .. x
end
local function outer()
	local function made(x)
		return debug.info(1, "n") .. x * 3
	end
	if made(1) then
		local function made(x)
			return debug.info(1, "n") .. x * 4
		end
		return made(2)
	end
	return made(3)
end
local function both()
	local first = made(1)
	local function made(x)
		return x + 5
	end
	return first, made(6)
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
local print2 = print
local madeResult = made(1)
local outerResult = outer()
local bothResult = both()
local v1 = 11
print2(madeResult, outerResult, bothResult, last(5))
