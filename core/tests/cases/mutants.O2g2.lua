local function curve(keys)
	return {
		IsA = function(_, class)
			return class == "FloatCurve"
		end,
		GetKeys = function()
			return keys
		end
	}
end
local function hasKeys(folder)
	local X2 = folder.X
	local Y2 = folder.Y
	local Z2 = folder.Z
	return (if X then X:IsA("FloatCurve") and #X:GetKeys() > 0 else false)
		or (if Y then Y:IsA("FloatCurve") and #Y:GetKeys() > 0 else false)
		or (if Z then Z:IsA("FloatCurve") and #Z:GetKeys() > 0 else false)
end
X = curve({1})
print(hasKeys({X = 1, Y = 2, Z = 3}), hasKeys({}))
X = nil
local function find(list, flag)
	for _ = 1, 1 do
		for _2, v in list do
			if v > 10 and flag then
				print("big", v)
				return found
			end
		end
	end
end
found = "yes"
local print2 = print
local list = {1, 2, 30, 40}
local v1 = false
local v2
for _ = 1, 1 do
	for _2, v in list do
		if v > 10 then
			print("big", v)
			v2 = found
			v1 = true
			break
		end
	end
	if v1 then
		break
	end
end
if not v1 then
	v2 = nil
end
for _, v in {1, 2} do
	if v > 10 then
	end
end
print2(v2, nil, find({1}, true))
