-- a recursive local function put where a local of an ended block was: it captures itself, not that
local out = {}
do
	local function helper(x)
		return if x > 1 then x + 1 else x
	end
	out[1] = helper
	out[2] = helper(1) + helper(2)
end
local function depth(t)
	if type(t) ~= "table" then
		return 0
	end
	local most = 0
	for _, v in t do
		most = math.max(most, depth(v))
	end
	return most + 1
end
print(out[2], depth({ 1, { 2, { 3 } } }))
