-- `limit > queue[1]` reads an upvalue first in the function and nothing in its copy, where it looks
-- like `queue[1] < limit`; and a caller that wants one value of a function that returns two somewhere
local queue = { 4, 9, 2 }
local function drain(limit, spare)
	local function open(value)
		if limit > queue[1] or limit >= queue[3] then
			return value
		end
		print("closed", value)
		return value
	end
	local function pick(value)
		limit = limit * 2
		if queue[2] == 9 then
			return limit, value
		end
		return value
	end
	local first = open(spare) or 1
	local second = pick(spare) or 2
	return first + second
end
print(drain(3, 5), drain(10, 6), drain(1, 7))
