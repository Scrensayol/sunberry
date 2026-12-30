local v1 = 0
local v2
v2 = function(p3)
	v1 += 1
	if p3 > 0 then
		v2(p3 - 1)
	end
end
v2(3)
local function isInside(parent, kind)
	while parent ~= nil do
		if parent.kind == kind then
			return true
		end
		parent = parent.parent
	end
	return false
end
local parent = {kind = "leaf", parent = {kind = "quote", parent = {kind = "doc"}}}
local function check(parent2, kind)
	if parent2 ~= nil and isInside(parent2, kind) then
		return "inside " .. kind
	end
	return "outside " .. kind
end
local v4 = {Asset = 1, Bundle = 2, Look = 3}
local v5 = {GamePass = 4, Product = 5}
local function isSupported(payload, p6)
	if type(payload) == "table" then
		local kind = payload.kind
		if kind == 1 or kind == 2 or kind == 3 then
			return true
		end
	end
	if p6 ~= 4 and p6 ~= 5 then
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
local function scan(p7, p8)
	if #p7 > 0 then
		local v9 = 0
		repeat
			v9 += 1
			if p7[v9] == p8 then
				v1 += 100
				return
			end
		until #p7 <= v9
		return
	end
	if p8 then
		v1 += 1
	end
end
local v10 = {1, 2, 3}
if #v10 > 0 then
	local v11 = 0
	repeat
		v11 += 1
		if v10[v11] == 2 then
			v1 += 100
			break
		end
	until #v10 <= v11
else
	v1 += 1
end
local v12 = {}
if #v12 > 0 then
	local v13 = 0
	repeat
		v13 += 1
		if v12[v13] == true then
			v1 += 100
			break
		end
	until #v12 <= v13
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
local function hasKeys(p14)
	local X = p14.X
	local Y = p14.Y
	local Z = p14.Z
	return (if not X then false else X:IsA("FloatCurve") and #X:GetKeys() > 0)
		or (if not Y then false else Y:IsA("FloatCurve") and #Y:GetKeys() > 0)
		or (if Z then Z:IsA("FloatCurve") and #Z:GetKeys() > 0 else false)
end
print(hasKeys({X = curve({}), Z = curve({1})}), hasKeys({}), hasKeys({Y = curve({1, 2})}))
local v15 = v1 > 3
print(
	v1,
	if parent ~= nil and isInside(parent, "quote") then "inside quote" else "outside quote",
	if parent ~= nil and isInside(parent, "table") then "inside table" else "outside table",
	"outside doc"
)
print(
	pick({payload = {kind = 2}, price = 7}),
	pick({payload = 1, request = {kind = 5}, price = 8}),
	pick({payload = {}, price = 9})
)
local print2 = print
local v16 = v15
if v1 > 1000 then
end
print2(v16, "no")
