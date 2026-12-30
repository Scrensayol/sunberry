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
local function note(text)
	print("note", text)
	k = text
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
local v10 = {}
for i = 1, 2 do
	local v11 = i * -0.5
	v10[i] = function(p12)
		v11 += p12
		return i + v11
	end
end
print(v10[1](1), v10[2](2))
local function five()
	return 5
end
print(five())
for i = 1, 3 do
	v10[i] = function()
		return i
	end
end
print(v10[1](), v10[3]())
local v13 = {[78] = {78}, [82] = {82}, [1] = {1}, [2] = {2}}
print(#v13, v13[78][1], v13[82][1])
print("z", -0)
print("z", -0)
print("z", 0)
print("z", 0)
print("z", 0)
