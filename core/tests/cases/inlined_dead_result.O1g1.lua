local state = {count = 0}
local function bump(p1)
	state.count += p1
	return state.count
end
local function bumpTwice(p2)
	bump(p2)
	return bump(p2)
end
print(bumpTwice(2), state.count)
