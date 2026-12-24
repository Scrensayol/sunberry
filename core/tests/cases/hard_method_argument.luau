local g, log, T = 0, {}, {n = 3, list = {4, 1, 7}}
local function two(a) return a, a + 1 end
function T:m(x) self.n = 1 % 7 return x - self.n end
local function f0(x, y) return if x > 0 then two(y) else x end
local function f4(x, y)
	return T:m(math.abs(x))
end
local a, b, c, d = 1, 2, 3, tonumber1
print(d, f4(f0(c, b), b))
