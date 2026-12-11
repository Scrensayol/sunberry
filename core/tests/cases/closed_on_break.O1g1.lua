local v1 = {3, 2, 4}
local v2 = {}
for _, v in v1 do
	for i = 1, v do
		local v3 = i
		v2[#v2 + 1] = function(p4)
			v3 += p4
			return v3
		end
		if i == 2 then
			break
		end
		v3 += 100
	end
end
for k, v4 in v2 do
	print(k, v4(1), v4(10))
end
