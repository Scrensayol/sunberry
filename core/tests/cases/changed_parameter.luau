-- helpers that change their own parameters, inlined after code whose registers they use again
local function scaled(n, by)
	if by == nil then
		by = 2
	end
	return n * by
end
local function clampTo(n, most)
	if n > most then
		n = most
	elseif n < 0 then
		n = 0
	end
	return n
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
	total = clampTo(total, 40)
end
print(total, scaled(total), scaled(total, 3), clampTo(-1, 5))
