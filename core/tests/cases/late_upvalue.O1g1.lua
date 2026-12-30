local sign = 40
local v1 = {1}
local function bump(p2)
	sign += p2
	return sign
end
for i = 1, 3 do
	local function step(dt)
		print("step", dt or false, if v1[2] then false else "s")
		sign %= math.sign(1e-7) - bump(string.len("%d%%"))
		local v3 = 127
		if math.sign(127 - math.huge) * (v1[1] % sign) == (1 / 0) then
			local v4 = v1
			local v5 = v1[1]
			v4[1] = v3
			v3 = v5
		end
		return true, math.floor(1e-7 // sign), tonumber("-3.5"), v3
	end
	sign = sign * 3 + i
	step(-i)
	print(sign)
end
print(sign, v1[1])
