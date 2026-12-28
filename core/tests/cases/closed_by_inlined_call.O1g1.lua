local v1 = {}
local v2, v3, v4, v5, v6, v7 = select("#", 1), 2, 3, 4, 5, 6
local v8 = select("#", 1, 2)
local function show()
	print("b", v8, v2, 6)
end
show()
for _ = 1, 1 do
	for i = 1, 3 do
		local v9 = i * 3
		v1[i] = function(p10)
			v9 += p10
			return i + v9
		end
	end
	print(v1[1](1), v1[1](1), v1[3](2))
end
