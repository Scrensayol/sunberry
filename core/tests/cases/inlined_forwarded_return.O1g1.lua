local function adjust(p1, p2)
	if p2 then
		p1 += 10
	end
	return p1
end
local function raised(p3)
	return adjust(p3, true)
end
print(raised(1), raised(-3))
