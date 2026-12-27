local function scaled(n, by)
	if by == nil then
		by = 2
	end
	return n * by
end
local function clampTo(n2, most)
	if most < n2 then
		n2 = most
	elseif n2 < 0 then
		n2 = 0
	end
	return n2
end
local function report(name, value)
	local text = name .. "=" .. value
	print(text, #text)
	return scaled(value, #name)
end
local total = 0
for i = 1, 3 do
	local label = "round" .. i
	total += report(label, scaled(i))
	if total > 40 then
		total = 40
	elseif total < 0 then
		total = 0
	end
end
print(total, scaled(total), scaled(total, 3), clampTo(-1, 5))
