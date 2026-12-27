-- functions of one name, where an inner one can hide an outer one nothing in there uses: a function
-- can tell what it's called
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
-- (this one uses it, so the inner one gets a number)
local function both()
	local first = made(1)
	local function made(x)
		return x + 5
	end
	return first, made(6)
end
-- (and a condition after the body sees what's in it)
local function last(limit)
	local function done(x)
		return x > limit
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
print(made(1), outer(), both(), last(5))
