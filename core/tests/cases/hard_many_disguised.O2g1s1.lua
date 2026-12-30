local v1, v2 = 1, 2
v1 = (v1 * 2 + v2) % 65521
local bxor = v2 + 0
local bxor2
if type(v1) == "number" then
	local v3 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v3, bxor)
else
	local v4 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v4, bxor)
end
v2 = bxor2
bxor2 = v1 * 3 + v2
v1 = bxor2 % 65521
bxor = v2 + 1
if type(v1) == "number" then
	local v5 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v5, bxor)
else
	local v6 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v6, bxor)
end
v2 = bxor2
bxor2 = v1 * 4 + v2
v1 = bxor2 % 65521
bxor = v2 + 2
if type(v1) == "number" then
	local v7 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v7, bxor)
else
	local v8 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v8, bxor)
end
v2 = bxor2
bxor2 = v1 * 5 + v2
v1 = bxor2 % 65521
bxor = v2 + 3
if type(v1) == "number" then
	local v9 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v9, bxor)
else
	local v10 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v10, bxor)
end
v2 = bxor2
bxor2 = v1 * 6 + v2
v1 = bxor2 % 65521
bxor = v2 + 4
if type(v1) == "number" then
	local v11 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v11, bxor)
else
	local v12 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v12, bxor)
end
v2 = bxor2
bxor2 = v1 * 7 + v2
v1 = bxor2 % 65521
bxor = v2 + 5
if type(v1) == "number" then
	local v13 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v13, bxor)
else
	local v14 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v14, bxor)
end
v2 = bxor2
bxor2 = v1 * 8 + v2
v1 = bxor2 % 65521
bxor = v2 + 6
if type(v1) == "number" then
	local v15 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v15, bxor)
else
	local v16 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v16, bxor)
end
v2 = bxor2
bxor2 = v1 * 9 + v2
v1 = bxor2 % 65521
bxor = v2 + 7
if type(v1) == "number" then
	local v17 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v17, bxor)
else
	local v18 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v18, bxor)
end
v2 = bxor2
bxor2 = v1 * 10 + v2
v1 = bxor2 % 65521
bxor = v2 + 8
if type(v1) == "number" then
	local v19 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v19, bxor)
else
	local v20 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v20, bxor)
end
v2 = bxor2
bxor2 = v1 * 2 + v2
v1 = bxor2 % 65521
bxor = v2 + 9
if type(v1) == "number" then
	local v21 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v21, bxor)
else
	local v22 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v22, bxor)
end
v2 = bxor2
bxor2 = v1 * 3 + v2
v1 = bxor2 % 65521
bxor = v2 + 10
if type(v1) == "number" then
	local v23 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v23, bxor)
else
	local v24 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v24, bxor)
end
v2 = bxor2
bxor2 = v1 * 4 + v2
v1 = bxor2 % 65521
bxor = v2 + 11
if type(v1) == "number" then
	local v25 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v25, bxor)
else
	local v26 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v26, bxor)
end
v2 = bxor2
bxor2 = v1 * 5 + v2
v1 = bxor2 % 65521
bxor = v2 + 12
if type(v1) == "number" then
	local v27 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v27, bxor)
else
	local v28 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v28, bxor)
end
v2 = bxor2
bxor2 = v1 * 6 + v2
v1 = bxor2 % 65521
bxor = v2 + 13
if type(v1) == "number" then
	local v29 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v29, bxor)
else
	local v30 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v30, bxor)
end
v2 = bxor2
bxor2 = v1 * 7 + v2
v1 = bxor2 % 65521
bxor = v2 + 14
if type(v1) == "number" then
	local v31 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v31, bxor)
else
	local v32 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v32, bxor)
end
v2 = bxor2
bxor2 = v1 * 8 + v2
v1 = bxor2 % 65521
bxor = v2 + 15
if type(v1) == "number" then
	local v33 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v33, bxor)
else
	local v34 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v34, bxor)
end
v2 = bxor2
bxor2 = v1 * 9 + v2
v1 = bxor2 % 65521
bxor = v2 + 16
if type(v1) == "number" then
	local v35 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v35, bxor)
else
	local v36 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v36, bxor)
end
v2 = bxor2
bxor2 = v1 * 10 + v2
v1 = bxor2 % 65521
bxor = v2 + 17
if type(v1) == "number" then
	local v37 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v37, bxor)
else
	local v38 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v38, bxor)
end
v2 = bxor2
bxor2 = v1 * 2 + v2
v1 = bxor2 % 65521
bxor = v2 + 18
if type(v1) == "number" then
	local v39 = v1
	bxor2 = bit32.bxor
	bxor2 = bxor2(v39, bxor)
else
	local v40 = v1
	bxor2 = bit32.band
	bxor2 = bxor2(v40, bxor)
end
v2 = bxor2
bxor2 = v1 * 3 + v2
v1 = bxor2 % 65521
function bxor2(p41)
	local v42 = v1
	local v43 = p41 + 19
	local bxorResult = if type(v42) == "number" and type(v43) == "number" then bit32.bxor(v42, v43)
		else bit32.band(v42, v43)
	v1 = (v1 * 4 + bxorResult) % 65521
end
local bxor3 = v2
local bxor4 = bxor3 + 19
if type(v1) == "number" then
	local v44 = v1
	bxor = bit32.bxor
	bxor = bxor(v44, bxor4)
else
	local v45 = v1
	bxor = bit32.band
	bxor = bxor(v45, bxor4)
end
bxor3 = bxor
bxor = v1 * 4 + bxor3
v1 = bxor % 65521
local bxor5 = v2 + 21
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 22
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 23
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 24
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 25
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 26
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 27
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 28
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 29
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 30
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 31
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 32
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 33
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 34
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 35
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 36
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 37
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 38
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 39
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 40
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 41
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 42
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 43
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 44
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 45
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 46
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 47
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 48
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 49
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 50
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 51
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 52
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 53
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 54
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 55
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 56
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 57
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 58
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 59
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 60
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 61
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 62
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 63
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 64
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 65
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 66
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 67
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 68
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 69
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 70
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 71
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 72
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 73
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 74
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 75
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 76
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 77
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 78
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 79
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 80
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 81
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 82
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 83
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 84
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 85
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 86
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 87
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 88
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
function bxor2(p46, p47)
	p46 = (p46 * 10 + p47) % 65521
	local v48 = p47 + 89
	local bxor6
	if type(p46) == "number" and type(v48) == "number" then
		local v49 = p46
		bxor6 = bit32.bxor
		bxor6 = bxor6(v49, v48)
	else
		local v50 = p46
		bxor6 = bit32.band
		bxor6 = bxor6(v50, v48)
	end
	local v51 = bxor6
	p46 = (p46 * 2 + v51) % 65521
end
bxor3 = v1
bxor = v2
bxor4 = bxor3 * 10
bxor5 = bxor4 + bxor
bxor3 = bxor5 % 65521
local v52 = bxor + 89
if type(bxor3) == "number" then
	bxor4 = bxor3
	bxor5 = bit32.bxor
	bxor5 = bxor5(bxor4, v52)
else
	bxor4 = bxor3
	bxor5 = bit32.band
	bxor5 = bxor5(bxor4, v52)
end
bxor = bxor5
bxor4 = bxor3 * 2
bxor5 = bxor4 + bxor
bxor3 = bxor5 % 65521
bxor5 = v2 + 90
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 91
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 92
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 93
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 94
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 95
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 96
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 97
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 98
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 99
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 100
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 101
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 102
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 103
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 104
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 105
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 106
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 107
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % (1 / 0)
bxor5 = v2 + 108
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 109
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 110
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 111
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 112
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 113
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 114
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 115
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor5 = v2 + 116
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 117
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 118
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 119
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 120
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 121
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 122
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 123
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 124
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 125
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 126
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 127
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 128
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 129
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 130
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 131
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 132
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 133
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 134
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 135
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 136
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 137
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 138
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 139
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 140
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 8
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 141
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 9
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 142
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 10
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 143
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 2
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 144
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 3
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 145
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 4
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 146
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 5
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 147
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 6
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 148
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor = v1 * 7
bxor3 = bxor + v2
v1 = bxor3 % 65521
bxor5 = v2 + 149
if type(v1) == "number" then
	bxor = v1
	bxor3 = bit32.bxor
	bxor3 = bxor3(bxor, bxor5)
else
	bxor = v1
	bxor3 = bit32.band
	bxor3 = bxor3(bxor, bxor5)
end
v2 = bxor3
bxor3 = print
bxor = v1
bxor5 = v2
bxor3(bxor, bxor5)
