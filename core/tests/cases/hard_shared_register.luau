-- rewritten code gives one register to values that have nothing to do with each other: a number, a
-- function, then a string. Each comes back as its own variable, declared where it's first set
local function f(k, a)
	while k > 0 do
		if k % 2 == 0 then
			local x = a + k
			while x > 5 do x = x - 3 end
			print(x)
		else
			local y = tostring(k)
			while #y < 4 do y = y .. "0" end
			print(y)
		end
		k = k - 1
	end
end
f(4, 6)
local function g(k, a, b)
	local out = 0
	if k > 1 then
		local x = a * 2
		out = out + x
	else
		local y = b * 3
		out = out - y
	end
	if k > 2 then
		local x = a * 4
		x = x + out
		out = x
	else
		local y = b * 5
		y = y - out
		out = y
	end
	if k > 3 then
		local x = tostring(a)
		out = out + #x
	else
		local y = { b }
		out = out + #y
	end
	return out
end
print(g(1, 2, 3), g(3, 2, 3), g(4, 2, 3))
