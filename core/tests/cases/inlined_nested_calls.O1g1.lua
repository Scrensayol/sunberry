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
local function countEvens(list)
	local count = 0
	for _, v in list do
		if isEven(v) then
			count += 1
		end
	end
	return count
end
print(eightfold(3), countEvens({1, 2, 3, 4}))
