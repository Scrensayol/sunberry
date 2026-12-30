local function classify(p1)
	if p1 < 0 then
		return "negative"
	elseif p1 == 0 then
		return "zero"
	elseif p1 % 2 == 0 then
		return "even"
	end
	return "odd"
end
local function sumUntil(predicate)
	local count, i = 0, 1
	while count < predicate do
		count += i
		i += 1
	end
	return count, i
end
local function firstPrimeAfter(p2)
	local v3 = p2
	repeat
		v3 += 1
		local v4 = v3 > 1
		for i = 2, math.floor(math.sqrt(v3)) do
			if v3 % i == 0 then
				v4 = false
				break
			end
		end
	until v4
	return v3
end
local v5 = {}
for _, v in ipairs({
	"a",
	"b",
	"a",
	"c",
	"b",
	"a"
}) do
	if v == "c" then
		continue
	end
	v5[v] = (v5[v] or 0) + 1
end
for k, v in pairs(v5) do
	print(k, v, classify(v))
end
for i = 10, 1, -3 do
	print(i, sumUntil(i), firstPrimeAfter(i))
end
