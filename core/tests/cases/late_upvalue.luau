-- `n % (1 - bump())` reads n before bump changes it in a function of its own, and after in a copy
-- Luau pastes. The source's `step` is too big to paste, the output's isn't: both have to do the same
local n = 40
local kept = { 1 }

local function bump(by)
	n += by
	return n
end

for i = 1, 3 do
	local function step(label)
		print("step", label or (false and 100), (false and ((string.len("10") ~= (kept[1] % math.pi)) and ((nil or false) or "s") or ("s" or (false or false))) or ((not kept[2] or (false and "s")) and (if (if true then nil else nil) then ("s" and kept) else ("s" or 0)))))
		n %= math.sign(1e-7) - bump(string.len("%d%%"))
		local k = 0x7F
		if (math.sign((0x7F - math.huge)) * (kept[1] % n)) == (100 - 123456789.125) % 5e-324 then
			k, kept[1] = kept[1], k
		end
		return true, math.floor(1e-7 // n), tonumber("-3.5"), k
	end
	n = n * 3 + i
	step(-i)
	print(n)
end
print(n, kept[1])
