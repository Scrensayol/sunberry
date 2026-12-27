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
local seen = {}
local k = 0
repeat
	k += 1
	local odd = k % 2 == 1
	if not odd then
		seen[#seen + 1] = k
	end
until k >= 9 or not odd and k > 6
print(table.concat(seen, ","), k)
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
local state = {n = 0}
local function step()
	state.n += 3
	return state.n
end
local trace = {}
repeat
	local before = state.n
	trace[#trace + 1] = before
	state.n += 3
until state.n > 10 and before > 5
print(table.concat(trace, ","), state.n)
