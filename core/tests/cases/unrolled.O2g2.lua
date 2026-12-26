local function f(t, k2)
	for i = 1, 4 do
		t[i] = i * k2
	end
	local s = 0
	for i2 = 10, 2, -4 do
		s += t[1] * i2
		print("step", i2, s)
	end
	for _ = 1, 3 do
		print("same")
	end
	for i3 = 0, 2 do
		if t[i3] then
			print(i3, t[i3 + 1])
		end
	end
	return s
end
print(f({}, 3))
local names = {"a", "b", "c"}
for i4 = 1, 3 do
	print(names[i4], i4)
end
local function g(t2, k3)
	local s2 = 0
	for i5 = 1, 4 do
		s2 += t2[i5] * i5
	end
	local text = ""
	for i6 = 1, 3 do
		text = text .. i6 .. ","
	end
	for i7 = 3, 1, -1 do
		local item = t2[i7]
		if k3 < item then
			print("item" .. i7, item, i7 * 2, i7 - 1)
		else
			t2["slot" .. i7 .. "x"] = item
		end
	end
	return s2, text
end
local function note(a)
	print("note", a)
	k = a
end
print(g({4, 5, 6, 7}, 4))
note(1)
note(2)
note(3)
for x = 0, 1, 0.5 do
	print(x)
end
for _ = 1, 2 do
	print(1)
end
local fs = {}
for i8 = 1, 2 do
	local j = i8 * -0.5
	fs[i8] = function(x2)
		j += x2
		return i8 + j
	end
end
print(fs[1](1), fs[2](2))
local function five()
	return 5
end
print(five())
for i9 = 1, 3 do
	fs[i9] = function()
		return i9
	end
end
print(fs[1](), fs[3]())
local hand = {[78] = {78}, [82] = {82}, [1] = {1}, [2] = {2}}
print(#hand, hand[78][1], hand[82][1])
print("z", -0)
print("z", -0)
print("z", 0)
print("z", 0)
print("z", 0)
