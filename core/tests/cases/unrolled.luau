-- small loops Luau writes out from O2 up: every round is on the same lines, which is how they're told
-- from the same thing written by hand (the calls and the table at the end)
local function f(t, k)
	for i = 1, 4 do
		t[i] = i * k
	end
	local s = 0
	for i = 10, 2, -4 do
		s += t[1] * i
		print("step", i, s)
	end
	for i = 1, 3 do
		print("same")
	end
	for i = 0, 2 do
		if t[i] then
			print(i, t[i + 1])
		end
	end
	return s
end
print(f({}, 3))
local names = { "a", "b", "c" }
for i = 1, 3 do
	print(names[i], i)
end
local function g(t, k)
	local s = 0
	for i = 1, 4 do
		s += t[i] * i
	end
	local text = ""
	for i = 1, 3 do
		text = text .. i .. ","
	end
	for i = 3, 1, -1 do
		local item = t[i]
		if item > k then
			print("item" .. i, item, i * 2, i - 1)
		else
			t["slot" .. i .. "x"] = item
		end
	end
	return s, text
end
local function note(a) print("note", a) k = a end
print(g({ 4, 5, 6, 7 }, 4))
note(1)
note(2)
note(3)
for x = 0, 1, 0.5 do print(x) end
print(1) print(1)
local fs = {}
for i = 1, 2 do
	local j = i * -0.5
	fs[i] = function(x) j += x return i + j end
end
print(fs[1](1), fs[2](2))
local K = 5
local function five() return K end
print(five())
for i = 1, 3 do
	fs[i] = function()
		return i
	end
end
print(fs[1](), fs[3]())
local hand = {
	[78] = { 78 }, [82] = { 82 },
	[1] = { 1 }, [2] = { 2 },
}
print(#hand, hand[78][1], hand[82][1])
local none = 0
for i = -2, 2 do
	print("z", none * (i * none))
end
