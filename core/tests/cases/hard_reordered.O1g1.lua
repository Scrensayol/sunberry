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
	local parent3 = parent2 ~= nil
	if parent3 and isInside(parent2, kind) then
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
	if p6 == 4 or p6 == 5 then
		return true
	end
	return false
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
	elseif p8 then
		v1 += 1
	end
end
scan({1, 2, 3}, 2)
scan({}, true)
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
local function hasKeys(p10)
	local X = p10.X
	local Y = p10.Y
	local Z = p10.Z
	return (if X then X:IsA("FloatCurve") and #X:GetKeys() > 0 else false)
		or (if Y then Y:IsA("FloatCurve") and #Y:GetKeys() > 0 else false)
		or (if Z then Z:IsA("FloatCurve") and #Z:GetKeys() > 0 else false)
end
print(hasKeys({X = curve({}), Z = curve({1})}), hasKeys({}), hasKeys({Y = curve({1, 2})}))
local v11 = v1 > 3
print(v1, check(parent, "quote"), check(parent, "table"), check(nil, "doc"))
print(
	pick({payload = {kind = 2}, price = 7}),
	pick({payload = 1, request = {kind = 5}, price = 8}),
	pick({payload = {}, price = 9})
)
local print2 = print
local v12 = v11
if v1 > 1000 then
end
print2(v12, "no")
