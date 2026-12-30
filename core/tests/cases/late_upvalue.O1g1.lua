local v1 = 40
local v2 = {1}
local function bump(p3)
	v1 += p3
	return v1
end
for i = 1, 3 do
	local function step(dt)
		print("step", dt or false, if v2[2] then false else "s")
		v1 %= math.sign(1e-7) - bump(string.len("%d%%"))
		local v4 = 127
		if math.sign(127 - math.huge) * (v2[1] % v1) == (1 / 0) then
			local v5 = v2
			local v6 = v2[1]
			v5[1] = v4
			v4 = v6
		end
		return true, math.floor(1e-7 // v1), tonumber("-3.5"), v4
	end
	v1 = v1 * 3 + i
	step(-i)
	print(v1)
end
print(v1, v2[1])
