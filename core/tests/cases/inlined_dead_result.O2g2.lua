local state = {count = 0}
local function bump(by)
	state.count += by
	return state.count
end
local function bumpTwice(by)
	bump(by)
	return bump(by)
end
local print2 = print
state.count += 2
local count = state.count
state.count += 2
print2(state.count, state.count)
