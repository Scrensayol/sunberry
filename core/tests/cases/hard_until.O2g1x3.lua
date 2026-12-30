local v1 = {}
local v2 = 0
repeat
	v2 += 1
	local v3 = v2 * 2
	v1[#v1 + 1] = function()
		v3 += 1
		return v3
	end
until v3 >= 6
print(#v1, v1[1](), v1[1](), v1[2](), v1[3]())
local v4 = 0
repeat
	local v5 = v4
	local v6 = function()
		v5 += 10
	end
	v4 += 1
	if v4 % 2 == 0 then
		v6()
	end
until v5 > 10
print("rounds", v4)
local v7 = {}
local v8 = 0
repeat
	v8 += 1
	local v9 = v8 % 2 == 1
	if not v9 then
		v7[#v7 + 1] = v8
	end
until v8 >= 9 or not v9 and v8 > 6
print(table.concat(v7, ","), v8)
local v10 = {}
local v11 = 0
repeat
	v11 += 1
	local v12 = 0
	local v13 = 0
	repeat
		v12 += 1
		local v14 = v11 * v12
		if v14 > 6 then
			break
		end
		v13 += 1
	until v14 % 4 == 0
	v10[#v10 + 1] = `{v11}:{v12}:{v13}`
until v13 == 0 or v11 == 5
print(table.concat(v10, " "))
local v15 = {}
local v16 = 0
while v16 < 3 do
	v16 += 1
	local v17 = v16
	repeat
		local v18 = v17 * 100
		v15[#v15 + 1] = function()
			return v18 + v17
		end
		v17 -= 1
	until v17 <= v16 - 2
end
local v19 = {}
for k, v in v15 do
	v19[k] = v()
end
print(table.concat(v19, ","))
local args = {n = 0}
local function step()
	args.n += 3
	return args.n
end
local v20 = {}
repeat
	local n = args.n
	v20[#v20 + 1] = n
	args.n += 3
until args.n > 10 and n > 5
print(table.concat(v20, ","), args.n)
