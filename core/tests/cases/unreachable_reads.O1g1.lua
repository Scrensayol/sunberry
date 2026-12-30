local function f(x)
	local v1 = math.clamp(x, -4, 4) * 2
	local v2 = (v1 + 0.5) % 3
	local v3 = 0
	while v3 < 2 and false do
		v3 += 1
		for k, v in {v1, v2, 4} do
			print(k, v)
		end
	end
	return v3, v2
end
print(f(1), f(9))
