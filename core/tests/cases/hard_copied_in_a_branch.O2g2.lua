local G = 0
local log = {}
local function note(...)
	log[#log + 1] = table.concat({...})
	return ...
end
local function fn0(a, b, c)
	if a and c >= 6 then
		if (c == b and c or c) < a then
			local function f26(x)
				return b + x
			end
		elseif b == 1 then
			local function f27(x2)
				b %= 1009
				return b + x2
			end
			note(f27(b), b)
		end
	else
		local v1 = c
		c = b
		b = v1
	end
	return a, b, c
end
note(fn0(1, 5, 8))
