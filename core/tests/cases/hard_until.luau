-- repeat ... until, whose condition sees the body's locals: locals a closure captured and then
-- changed, a fresh local each time round, continue that skips straight to the condition, and
-- repeat loops nested in each other with break
local fns = {}
local i = 0
repeat
	i += 1
	local doubled = i * 2
	fns[#fns + 1] = function()
		doubled += 1
		return doubled
	end
	local stop = doubled >= 6
until stop
print(#fns, fns[1](), fns[1](), fns[2](), fns[3]())

-- the closure changes the local the condition reads
local rounds = 0
repeat
	local n = rounds
	local bump = function()
		n += 10
	end
	rounds += 1
	if rounds % 2 == 0 then
		bump()
	end
until n > 10
print("rounds", rounds)

-- continue goes to the condition, which still sees locals declared before it
local seen = {}
local k = 0
repeat
	k += 1
	local odd = k % 2 == 1
	if odd then
		continue
	end
	seen[#seen + 1] = k
until k >= 9 or (not odd and k > 6)
print(table.concat(seen, ","), k)

-- nested repeats, break out of the inner one, conditions on both levels' locals
local out = {}
local a = 0
repeat
	a += 1
	local b = 0
	local hits = 0
	repeat
		b += 1
		local prod = a * b
		if prod > 6 then
			break
		end
		hits += 1
	until prod % 4 == 0
	out[#out + 1] = `{a}:{b}:{hits}`
until hits == 0 or a == 5
print(table.concat(out, " "))

-- a while loop and a repeat loop sharing an upvalue through closures made in both
local acc = {}
local x = 0
while x < 3 do
	x += 1
	local w = x
	repeat
		local r = w * 100
		acc[#acc + 1] = function()
			return r + w
		end
		w -= 1
	until w <= x - 2
end
local sums = {}
for j, f in acc do
	sums[j] = f()
end
print(table.concat(sums, ","))

-- the condition calls a function that changes what the body will see next time
local state = { n = 0 }
local function step()
	state.n += 3
	return state.n
end
local trace = {}
repeat
	local before = state.n
	trace[#trace + 1] = before
until step() > 10 and before > 5
print(table.concat(trace, ","), state.n)
