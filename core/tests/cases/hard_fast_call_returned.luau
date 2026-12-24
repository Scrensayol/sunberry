local log, G = {}, 0
local function note(...) log[#log + 1] = table.concat{...} return ... end
local function fn3(a, b, c)
	local v59
	v59 = v59 or (math.max(2) * 3)
	if 1 then return 1, math.min(8, c) end
	local function f84(x)  return v59 + x end
end
note(fn3(3, 2, 7))
print(2) for _, v in log do print(v) end
