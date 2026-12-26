local function run(p1)
	print("always", p1)
	if p1 > 1 then
		print("on")
	end
	return p1
end
print(run(1), run(2))
