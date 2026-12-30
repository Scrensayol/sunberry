local function made(p1)
	return debug.info(1, "n") .. p1
end
local function outer()
	local function made(p2)
		return debug.info(1, "n") .. p2 * 3
	end
	if made(1) then
		local function made(p3)
			return debug.info(1, "n") .. p3 * 4
		end
		return made(2)
	end
	return made(3)
end
local function both()
	local madeResult = made(1)
	local function made(p4)
		return p4 + 5
	end
	return madeResult, made(6)
end
local function last(player)
	local function done(p5)
		return player < p5
	end
	local count = 0
	repeat
		count += 1
		local function step()
			return count * 2
		end
	until done(step())
	return count, debug.info(done, "n")
end
print(made(1), outer(), both(), last(5))
