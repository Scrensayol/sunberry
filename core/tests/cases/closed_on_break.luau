-- a loop variable a closure captured, left by a break that closes it: on the way past the break
-- the variable is still the one the closure shares, so the write after it is an assignment the
-- closure sees (not a fresh local)
local limits = { 3, 2, 4 }
local made = {}
for _, limit in limits do
	for j = 1, limit do
		local own = j
		made[#made + 1] = function(d)
			own += d
			return own
		end
		if j == 2 then
			break
		end
		own += 100
	end
end
for i, f in made do
	print(i, f(1), f(10))
end
