local limits = {3, 2, 4}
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
