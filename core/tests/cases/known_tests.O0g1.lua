local v1 = false
local function run(p2)
	print("always", p2)
	if p2 > 1 then
		print("on")
	end
	return p2
end
print(run(1), run(2))
