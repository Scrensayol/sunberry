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
local function g(k, a, b)
	local out = 0
	if k > 1 then
		local x = a * 2
		out += x
	else
		local y = b * 3
		out -= y
	end
	if k > 2 then
		local x = a * 4
		x += out
		out = x
	else
		local y = b * 5
		y -= out
		out = y
	end
	if k > 3 then
		local x = tostring(a)
		out += #x
	else
		local y = {b}
		out += #y
	end
	return out
end
local print2 = print
local out = 0 - 9
out = 15 - out
out += #{3}
local out2 = 0 + 4
out2 = 8 + out2
out2 += #{3}
local out3 = 0 + 4
out3 = 8 + out3
out3 += #tostring(2)
print2(out, out2, out3)
