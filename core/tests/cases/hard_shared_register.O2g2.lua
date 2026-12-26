local function f(k, a)
	while k > 0 do
		if k % 2 == 0 then
			local x = a + k
			while x > 5 do
				x -= 3
			end
			print(x)
		else
			local y = tostring(k)
			while #y < 4 do
				y ..= "0"
			end
			print(y)
		end
		k -= 1
	end
end
f(4, 6)
local function g(k2, a2, b)
	local out = 0
	if k2 > 1 then
		local x2 = a2 * 2
		out += x2
	else
		local y2 = b * 3
		out -= y2
	end
	if k2 > 2 then
		local x3 = a2 * 4
		x3 += out
		out = x3
	else
		local y3 = b * 5
		y3 -= out
		out = y3
	end
	if k2 > 3 then
		local x4 = tostring(a2)
		out += #x4
	else
		local y4 = {b}
		out += #y4
	end
	return out
end
local v1 = print
local out2 = 0 - 9
out2 = 15 - out2
out2 += #{3}
local out3 = 0 + 4
out3 = 8 + out3
out3 += #{3}
local out4 = 0 + 4
out4 = 8 + out4
out4 += #tostring(2)
v1(out2, out3, out4)
