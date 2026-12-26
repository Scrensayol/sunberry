-- tests that can only go one way, as O0 leaves them, and constants an inner function reads
local DEBUG = false
local function run(a)
	if DEBUG then
		print("debug", a)
	end
	if 7 * 0 == 1 then
		print("never")
	elseif #"abc" == 3 then
		print("always", a)
	end
	while false do
		print("never")
	end
	local on = a > 1
	if on and not DEBUG then
		print("on")
	end
	return a
end
print(run(1), run(2))
