local v1, v2 = 1, 2
v1 = (v1 * 2 + v2) % 65521
local bxor = v2 + 0
local v3
if type(v1) == "number" then
	local v4 = v1
	v3 = bit32.bxor
	v3 = v3(v4, bxor)
else
	local v5 = v1
	v3 = bit32.band
	v3 = v3(v5, bxor)
end
v2 = v3
v3 = v1 * 3 + v2
v1 = v3 % 65521
bxor = v2 + 1
if type(v1) == "number" then
	local v6 = v1
	v3 = bit32.bxor
	v3 = v3(v6, bxor)
else
	local v7 = v1
	v3 = bit32.band
	v3 = v3(v7, bxor)
end
v2 = v3
v3 = v1 * 4 + v2
v1 = v3 % 65521
bxor = v2 + 2
if type(v1) == "number" then
	local v8 = v1
	v3 = bit32.bxor
	v3 = v3(v8, bxor)
else
	local v9 = v1
	v3 = bit32.band
	v3 = v3(v9, bxor)
end
v2 = v3
v3 = v1 * 5 + v2
v1 = v3 % 65521
bxor = v2 + 3
if type(v1) == "number" then
	local v10 = v1
	v3 = bit32.bxor
	v3 = v3(v10, bxor)
else
	local v11 = v1
	v3 = bit32.band
	v3 = v3(v11, bxor)
end
v2 = v3
v3 = v1 * 6 + v2
v1 = v3 % 65521
bxor = v2 + 4
if type(v1) == "number" then
	local v12 = v1
	v3 = bit32.bxor
	v3 = v3(v12, bxor)
else
	local v13 = v1
	v3 = bit32.band
	v3 = v3(v13, bxor)
end
v2 = v3
v3 = v1 * 7 + v2
v1 = v3 % 65521
bxor = v2 + 5
if type(v1) == "number" then
	local v14 = v1
	v3 = bit32.bxor
	v3 = v3(v14, bxor)
else
	local v15 = v1
	v3 = bit32.band
	v3 = v3(v15, bxor)
end
v2 = v3
v3 = v1 * 8 + v2
v1 = v3 % 65521
bxor = v2 + 6
if type(v1) == "number" then
	local v16 = v1
	v3 = bit32.bxor
	v3 = v3(v16, bxor)
else
	local v17 = v1
	v3 = bit32.band
	v3 = v3(v17, bxor)
end
v2 = v3
v3 = v1 * 9 + v2
v1 = v3 % 65521
bxor = v2 + 7
if type(v1) == "number" then
	local v18 = v1
	v3 = bit32.bxor
	v3 = v3(v18, bxor)
else
	local v19 = v1
	v3 = bit32.band
	v3 = v3(v19, bxor)
end
v2 = v3
v3 = v1 * 10 + v2
v1 = v3 % 65521
bxor = v2 + 8
if type(v1) == "number" then
	local v20 = v1
	v3 = bit32.bxor
	v3 = v3(v20, bxor)
else
	local v21 = v1
	v3 = bit32.band
	v3 = v3(v21, bxor)
end
v2 = v3
v3 = v1 * 2 + v2
v1 = v3 % 65521
bxor = v2 + 9
if type(v1) == "number" then
	local v22 = v1
	v3 = bit32.bxor
	v3 = v3(v22, bxor)
else
	local v23 = v1
	v3 = bit32.band
	v3 = v3(v23, bxor)
end
v2 = v3
v3 = v1 * 3 + v2
v1 = v3 % 65521
bxor = v2 + 10
if type(v1) == "number" then
	local v24 = v1
	v3 = bit32.bxor
	v3 = v3(v24, bxor)
else
	local v25 = v1
	v3 = bit32.band
	v3 = v3(v25, bxor)
end
v2 = v3
v3 = v1 * 4 + v2
v1 = v3 % 65521
bxor = v2 + 11
if type(v1) == "number" then
	local v26 = v1
	v3 = bit32.bxor
	v3 = v3(v26, bxor)
else
	local v27 = v1
	v3 = bit32.band
	v3 = v3(v27, bxor)
end
v2 = v3
v3 = v1 * 5 + v2
v1 = v3 % 65521
bxor = v2 + 12
if type(v1) == "number" then
	local v28 = v1
	v3 = bit32.bxor
	v3 = v3(v28, bxor)
else
	local v29 = v1
	v3 = bit32.band
	v3 = v3(v29, bxor)
end
v2 = v3
v3 = v1 * 6 + v2
v1 = v3 % 65521
bxor = v2 + 13
if type(v1) == "number" then
	local v30 = v1
	v3 = bit32.bxor
	v3 = v3(v30, bxor)
else
	local v31 = v1
	v3 = bit32.band
	v3 = v3(v31, bxor)
end
v2 = v3
v3 = v1 * 7 + v2
v1 = v3 % 65521
bxor = v2 + 14
if type(v1) == "number" then
	local v32 = v1
	v3 = bit32.bxor
	v3 = v3(v32, bxor)
else
	local v33 = v1
	v3 = bit32.band
	v3 = v3(v33, bxor)
end
v2 = v3
v3 = v1 * 8 + v2
v1 = v3 % 65521
bxor = v2 + 15
if type(v1) == "number" then
	local v34 = v1
	v3 = bit32.bxor
	v3 = v3(v34, bxor)
else
	local v35 = v1
	v3 = bit32.band
	v3 = v3(v35, bxor)
end
v2 = v3
v3 = v1 * 9 + v2
v1 = v3 % 65521
bxor = v2 + 16
if type(v1) == "number" then
	local v36 = v1
	v3 = bit32.bxor
	v3 = v3(v36, bxor)
else
	local v37 = v1
	v3 = bit32.band
	v3 = v3(v37, bxor)
end
v2 = v3
v3 = v1 * 10 + v2
v1 = v3 % 65521
bxor = v2 + 17
if type(v1) == "number" then
	local v38 = v1
	v3 = bit32.bxor
	v3 = v3(v38, bxor)
else
	local v39 = v1
	v3 = bit32.band
	v3 = v3(v39, bxor)
end
v2 = v3
v3 = v1 * 2 + v2
v1 = v3 % 65521
bxor = v2 + 18
if type(v1) == "number" then
	local v40 = v1
	v3 = bit32.bxor
	v3 = v3(v40, bxor)
else
	local v41 = v1
	v3 = bit32.band
	v3 = v3(v41, bxor)
end
v2 = v3
v3 = v1 * 3 + v2
v1 = v3 % 65521
function v3(p42)
	local v43 = v1
	local v44 = p42 + 19
	local bxorResult = if type(v43) == "number" and type(v44) == "number" then bit32.bxor(v43, v44)
		else bit32.band(v43, v44)
	v1 = (v1 * 4 + bxorResult) % 65521
end
local bxor2 = v2
local v45 = bxor2 + 19
if type(v1) == "number" then
	local v46 = v1
	bxor = bit32.bxor
	bxor = bxor(v46, v45)
else
	local v47 = v1
	bxor = bit32.band
	bxor = bxor(v47, v45)
end
bxor2 = bxor
bxor = v1 * 4 + bxor2
v1 = bxor % 65521
local bxor3 = v2 + 21
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 22
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 23
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 24
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 25
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 26
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 27
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 28
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 29
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 30
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 31
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 32
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 33
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 34
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 35
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 36
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 37
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 38
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 39
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 40
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 41
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 42
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 43
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 44
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 45
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 46
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 47
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 48
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 49
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 50
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 51
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 52
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 53
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 54
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 55
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 56
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 57
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 58
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 59
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 60
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 61
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 62
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 63
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 64
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 65
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 66
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 67
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 68
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 69
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 70
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 71
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 72
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 73
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 74
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 75
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 76
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 77
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 78
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 79
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 80
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 81
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 82
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 83
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 84
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 85
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 86
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 87
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 88
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
function v3(p48, p49)
	p48 = (p48 * 10 + p49) % 65521
	local v50 = p49 + 89
	local v51
	if type(p48) == "number" and type(v50) == "number" then
		local v52 = p48
		v51 = bit32.bxor
		v51 = v51(v52, v50)
	else
		local v53 = p48
		v51 = bit32.band
		v51 = v51(v53, v50)
	end
	local v54 = v51
	p48 = (p48 * 2 + v54) % 65521
end
bxor2 = v1
bxor = v2
v45 = bxor2 * 10
bxor3 = v45 + bxor
bxor2 = bxor3 % 65521
local v55 = bxor + 89
if type(bxor2) == "number" then
	v45 = bxor2
	bxor3 = bit32.bxor
	bxor3 = bxor3(v45, v55)
else
	v45 = bxor2
	bxor3 = bit32.band
	bxor3 = bxor3(v45, v55)
end
bxor = bxor3
v45 = bxor2 * 2
bxor3 = v45 + bxor
bxor2 = bxor3 % 65521
bxor3 = v2 + 90
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 91
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 92
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 93
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 94
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 95
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 96
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 97
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 98
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 99
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 100
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 101
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 102
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 103
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 104
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 105
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 106
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 107
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % (1 / 0)
bxor3 = v2 + 108
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 109
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 110
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 111
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 112
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 113
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 114
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 115
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor3 = v2 + 116
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 117
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 118
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 119
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 120
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 121
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 122
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 123
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 124
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 125
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 126
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 127
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 128
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 129
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 130
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 131
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 132
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 133
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 134
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 135
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 136
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 137
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 138
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 139
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 140
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 8
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 141
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 9
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 142
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 10
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 143
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 2
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 144
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 3
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 145
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 4
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 146
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 5
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 147
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 6
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 148
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor = v1 * 7
bxor2 = bxor + v2
v1 = bxor2 % 65521
bxor3 = v2 + 149
if type(v1) == "number" then
	bxor = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(bxor, bxor3)
else
	bxor = v1
	bxor2 = bit32.band
	bxor2 = bxor2(bxor, bxor3)
end
v2 = bxor2
bxor2 = print
bxor = v1
bxor3 = v2
bxor2(bxor, bxor3)
