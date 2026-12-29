-- a helper call whose result nobody uses still computes that result before the next call
local state = { count = 0 }
local function bump(by)
	state.count += by
	return state.count
end
local function bumpTwice(by)
	bump(by)
	return bump(by)
end
print(bumpTwice(2), state.count)
