local v1 = {flag = false}
local function f(p2, p3)
	local count = 0
	while true do
		count += 1
		local flag = v1.flag
		local v4 = p2
		if not v4 then
			local flag2 = v1.flag
			v4 = "s"
		end
		if v4 then
			v1.flag = type(p2) == "string"
			print("set", v1.flag)
		end
		if p3 <= count then
			break
		end
		return count
	end
	return count
end
print(f(nil, 3), f("x", 1), v1.flag)
