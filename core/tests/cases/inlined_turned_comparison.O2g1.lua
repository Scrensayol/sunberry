local v1 = {4, 9, 2}
local function drain(p2, p3)
	local function open(p4)
		if p2 > v1[1] or p2 >= v1[3] then
			return p4
		end
		print("closed", p4)
		return p4
	end
	local function pick(p5)
		p2 = p2 * 2
		if v1[2] == 9 then
			return p2, p5
		end
		return p5
	end
	local openResult = open(p3) or 1
	local pickResult = pick(p3) or 2
	return openResult + pickResult
end
print(drain(3, 5), drain(10, 6), drain(1, 7))
