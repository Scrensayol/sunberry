-- helpers pasted into helpers whose copied bodies start with another helper's lines
local function double(x)
	return x * 2
end
local function quadruple(x)
	return double(double(x))
end
local function eightfold(x)
	return double(quadruple(x))
end
local function isOdd(x)
	return x % 2 == 1
end
local function isEven(x)
	return not isOdd(x)
end
local function countEvens(list)
	local n = 0
	for _, v in list do
		if isEven(v) then
			n += 1
		end
	end
	return n
end
print(eightfold(3), countEvens({ 1, 2, 3, 4 }))
