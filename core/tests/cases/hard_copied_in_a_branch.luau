local log, G = {}, 0
local function note(...) log[#log + 1] = table.concat{...} return ... end
local function fn0(a, b, c)
	if (a and 6 <= c) then
		if (c == b and c or c) < a then
			local function f26(x)  return b + x end
		else
			if b == 1 then
				local function f27(x) b = b % 1009 return b + x end
				note(f27(b), b)
			end
		end
	else
		b, c = c, b
	end
	return a, b, c
end
note(fn0(1, 5, 8))
