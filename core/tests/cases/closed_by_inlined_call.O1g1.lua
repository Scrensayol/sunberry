local v1 = {}
local length, v2, v3, v4, v5, v6 = select("#", 1), 2, 3, 4, 5, 6
local length2 = select("#", 1, 2)
local function show()
	print("b", length2, length, 6)
end
show()
for _ = 1, 1 do
	for i = 1, 3 do
		local v7 = i * 3
		v1[i] = function(p8)
			v7 += p8
			return i + v7
		end
	end
	print(v1[1](1), v1[1](1), v1[3](2))
end
