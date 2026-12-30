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
	local count = 0
	for i = 1, 4 do
		count += p5[i] * i
	end
	local v7 = ""
	for i = 1, 3 do
		v7 = v7 .. i .. ","
	end
	for i = 3, 1, -1 do
		local v8 = p5[i]
		if p6 < v8 then
			print("item" .. i, v8, i * 2, i - 1)
		else
			p5["slot" .. i .. "x"] = v8
		end
	end
	return count, v7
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
local v9 = {}
for i = 1, 2 do
	local v10 = i * -0.5
	v9[i] = function(p11)
		v10 += p11
		return i + v10
	end
end
print(v9[1](1), v9[2](2))
local function five()
	return 5
end
print(five())
for i = 1, 3 do
	v9[i] = function()
		return i
	end
end
print(v9[1](), v9[3]())
local v12 = {[78] = {78}, [82] = {82}, [1] = {1}, [2] = {2}}
print(#v12, v12[78][1], v12[82][1])
print("z", -0)
print("z", -0)
print("z", 0)
print("z", 0)
print("z", 0)
