local v1 = 0
local v2
v2 = function(p3)
	v1 += 1
	if p3 > 0 then
		v2(p3 - 1)
	end
end
v2(3)
local function isInside(parent, p4)
	while parent ~= nil do
		if parent.kind == p4 then
			return true
		end
		parent = parent.parent
	end
	return false
end
local v5 = {kind = "leaf", parent = {kind = "quote", parent = {kind = "doc"}}}
local function check(label, value)
	if label ~= nil and isInside(label, value) then
		return "inside " .. value
	end
	return "outside " .. value
end
local v6 = {Asset = 1, Bundle = 2, Look = 3}
local v7 = {GamePass = 4, Product = 5}
local function isSupported(payload, p8)
	if type(payload) == "table" then
		local kind = payload.kind
		if kind == 1 or kind == 2 or kind == 3 then
			return true
		end
	end
	if p8 ~= 4 and p8 ~= 5 then
		return false
	end
	return true
end
local function pick(action)
	if action == nil then
		return nil
	end
	if not isSupported(action.payload, action.request and action.request.kind) then
		return nil
	end
	return action.price
end
local function scan(p9, p10)
	if #p9 > 0 then
		local v11 = 0
		repeat
			v11 += 1
			if p9[v11] == p10 then
				v1 += 100
				return
			end
		until #p9 <= v11
		return
	end
	if p10 then
		v1 += 1
	end
end
local v12 = {1, 2, 3}
if #v12 > 0 then
	local v13 = 0
	repeat
		v13 += 1
		if v12[v13] == 2 then
			v1 += 100
			break
		end
	until #v12 <= v13
else
	v1 += 1
end
local v14 = {}
if #v14 > 0 then
	local v15 = 0
	repeat
		v15 += 1
		if v14[v15] == true then
			v1 += 100
			break
		end
	until #v14 <= v15
else
	v1 += 1
end
local function curve(keys)
	return {
		IsA = function(_, className)
			return className == "FloatCurve"
		end,
		GetKeys = function()
			return keys
		end
	}
end
local function hasKeys(p16)
	local X = p16.X
	local Y = p16.Y
	local Z = p16.Z
	return (if not X then false else X:IsA("FloatCurve") and #X:GetKeys() > 0)
		or (if not Y then false else Y:IsA("FloatCurve") and #Y:GetKeys() > 0)
		or (if Z then Z:IsA("FloatCurve") and #Z:GetKeys() > 0 else false)
end
print(hasKeys({X = curve({}), Z = curve({1})}), hasKeys({}), hasKeys({Y = curve({1, 2})}))
local v17 = v1 > 3
print(
	v1,
	if v5 ~= nil and isInside(v5, "quote") then "inside quote" else "outside quote",
	if v5 ~= nil and isInside(v5, "table") then "inside table" else "outside table",
	"outside doc"
)
print(
	pick({payload = {kind = 2}, price = 7}),
	pick({payload = 1, request = {kind = 5}, price = 8}),
	pick({payload = {}, price = 9})
)
local print2 = print
local v18 = v17
if v1 > 1000 then
end
print2(v18, "no")
