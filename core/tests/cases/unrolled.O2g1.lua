local function f(p1, p2)
	for i = 1, 4 do
		p1[i] = i * p2
	end
	local v3 = 0
	for i = 10, 2, -4 do
		v3 += p1[1] * i
		print("step", i, v3)
	end
	for _ = 1, 3 do
		print("same")
	end
	for i = 0, 2 do
		if p1[i] then
			print(i, p1[i + 1])
		end
	end
	return v3
end
print(f({}, 3))
local v4 = {"a", "b", "c"}
for i = 1, 3 do
	print(v4[i], i)
end
local function g(p5, p6)
	local v7 = 0
	for i = 1, 4 do
		v7 += p5[i] * i
	end
	local v8 = ""
	for i = 1, 3 do
		v8 = v8 .. i .. ","
	end
	for i = 3, 1, -1 do
		local v9 = p5[i]
		if p6 < v9 then
			print("item" .. i, v9, i * 2, i - 1)
		else
			p5["slot" .. i .. "x"] = v9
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
for i = 0, 1, 0.5 do
	print(i)
end
for _ = 1, 2 do
	print(1)
end
local v11 = {}
for i = 1, 2 do
	local v12 = i * -0.5
	v11[i] = function(p13)
		v12 += p13
		return i + v12
	end
end
print(v11[1](1), v11[2](2))
local function five()
	return 5
end
print(five())
for i = 1, 3 do
	v11[i] = function()
		return i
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
