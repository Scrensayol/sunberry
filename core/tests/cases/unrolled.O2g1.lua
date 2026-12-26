local function f(p1, p2)
	for i = 1, 4 do
		p1[i] = i * p2
	end
	local v3 = 0
	for i2 = 10, 2, -4 do
		v3 += p1[1] * i2
		print("step", i2, v3)
	end
	for _ = 1, 3 do
		print("same")
	end
	for i3 = 0, 2 do
		if p1[i3] then
			print(i3, p1[i3 + 1])
		end
	end
	return v3
end
print(f({}, 3))
local v4 = {"a", "b", "c"}
for i4 = 1, 3 do
	print(v4[i4], i4)
end
local function g(p5, p6)
	local v7 = 0
	for i5 = 1, 4 do
		v7 += p5[i5] * i5
	end
	local v8 = ""
	for i6 = 1, 3 do
		v8 = v8 .. i6 .. ","
	end
	for i7 = 3, 1, -1 do
		local v9 = p5[i7]
		if p6 < v9 then
			print("item" .. i7, v9, i7 * 2, i7 - 1)
		else
			p5["slot" .. i7 .. "x"] = v9
		end
	end
	return v7, v8
end
local function note(p10)
	print("note", p10)
	k = p10
end
print(g({4, 5, 6, 7}, 4))
note(1)
note(2)
note(3)
for i8 = 0, 1, 0.5 do
	print(i8)
end
for _ = 1, 2 do
	print(1)
end
local v11 = {}
for i9 = 1, 2 do
	local v12 = i9 * -0.5
	v11[i9] = function(p13)
		v12 += p13
		return i9 + v12
	end
end
print(v11[1](1), v11[2](2))
local function five()
	return 5
end
print(five())
for i10 = 1, 3 do
	v11[i10] = function()
		return i10
	end
end
print(v11[1](), v11[3]())
local v14 = {[78] = {78}, [82] = {82}, [1] = {1}, [2] = {2}}
print(#v14, v14[78][1], v14[82][1])
print("z", -0)
print("z", -0)
print("z", 0)
print("z", 0)
print("z", 0)
