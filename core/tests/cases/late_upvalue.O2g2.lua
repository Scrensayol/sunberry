local n = 40
local kept = {1}
local function bump(by)
	n += by
	return n
end
for i = 1, 3 do
	local function step(label)
		print("step", label or false, if kept[2] then false else "s")
		local v1 = n
		n = v1 % (1 - bump(4))
		local k = 127
		if -1 * (kept[1] % n) == (1 / 0) then
			local v2 = kept
			local v3 = kept[1]
			v2[1] = k
			k = v3
		end
		return true, math.floor(1e-7 // n), tonumber("-3.5"), k
	end
	n = n * 3 + i
	step(-i)
	print(n)
end
print(n, kept[1])
