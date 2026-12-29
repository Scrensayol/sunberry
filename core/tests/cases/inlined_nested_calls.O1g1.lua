local function double(p1)
	return p1 * 2
end
local function quadruple(p2)
	return double(double(p2))
end
local function eightfold(p3)
	return double(quadruple(p3))
end
local function isOdd(p4)
	return p4 % 2 == 1
end
local function isEven(p5)
	return not isOdd(p5)
end
local function countEvens(p6)
	local v7 = 0
	for _, v in p6 do
		if isEven(v) then
			v7 += 1
		end
	end
	return v7
end
print(eightfold(3), countEvens({1, 2, 3, 4}))
