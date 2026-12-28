local function run(p1)
	print("always", p1)
	local v2 = p1 > 1
	if v2 then
		print("on")
	end
	return p1
end
print(run(1), run(2))
