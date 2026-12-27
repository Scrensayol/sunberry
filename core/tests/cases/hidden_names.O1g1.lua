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
	local v4 = made(1)
	local function made(p5)
		return p5 + 5
	end
	return v4, made(6)
end
local function last(p6)
	local function done(p7)
		return p6 < p7
	end
	local v8 = 0
	repeat
		v8 += 1
		local function step()
			return v8 * 2
		end
	until done(step())
	return v8, debug.info(done, "n")
end
print(made(1), outer(), both(), last(5))
