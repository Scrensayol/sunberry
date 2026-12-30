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
local parts = {}
local v7 = 0
repeat
	v7 += 1
	local v8 = v7 % 2 == 1
	if not v8 then
		parts[#parts + 1] = v7
	end
until v7 >= 9 or not v8 and v7 > 6
print(table.concat(parts, ","), v7)
local parts2 = {}
local v9 = 0
repeat
	v9 += 1
	local v10 = 0
	local v11 = 0
	repeat
		v10 += 1
		local v12 = v9 * v10
		if v12 > 6 then
			break
		end
		v11 += 1
	until v12 % 4 == 0
	parts2[#parts2 + 1] = `{v9}:{v10}:{v11}`
until v11 == 0 or v9 == 5
print(table.concat(parts2, " "))
local v13 = {}
local count = 0
while count < 3 do
	count += 1
	local v14 = count
	repeat
		local v15 = v14 * 100
		v13[#v13 + 1] = function()
			return v15 + v14
		end
		v14 -= 1
	until v14 <= count - 2
end
local parts3 = {}
for k, v in v13 do
	parts3[k] = v()
end
print(table.concat(parts3, ","))
local v16 = {n = 0}
local function step()
	v16.n += 3
	return v16.n
end
local parts4 = {}
repeat
	local n = v16.n
	parts4[#parts4 + 1] = n
	v16.n += 3
until v16.n > 10 and n > 5
print(table.concat(parts4, ","), v16.n)
