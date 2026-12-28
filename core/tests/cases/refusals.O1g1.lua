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
local function check(p6, p7)
	local v8 = p6 ~= nil
	if v8 and isInside(p6, p7) then
		return "inside " .. p7
	end
	return "outside " .. p7
end
local v9 = {Asset = 1, Bundle = 2, Look = 3}
local v10 = {GamePass = 4, Product = 5}
local function isSupported(payload, p11)
	if type(payload) == "table" then
		local kind = payload.kind
		if kind == 1 or kind == 2 or kind == 3 then
			return true
		end
	end
	if p11 == 4 or p11 == 5 then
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
local function scan(p12, p13)
	if #p12 > 0 then
		local v14 = 0
		repeat
			v14 += 1
			if p12[v14] == p13 then
				v1 += 100
				return
			end
		until #p12 <= v14
	elseif p13 then
		v1 += 1
	end
end
scan({1, 2, 3}, 2)
scan({}, true)
local function curve(p15)
	return {
		IsA = function(_, p16)
			return p16 == "FloatCurve"
		end,
		GetKeys = function()
			return p15
		end
	}
end
local function hasKeys(p17)
	local X = p17.X
	local Y = p17.Y
	local Z = p17.Z
	return (if X then X:IsA("FloatCurve") and #X:GetKeys() > 0 else false)
		or (if Y then Y:IsA("FloatCurve") and #Y:GetKeys() > 0 else false)
		or (if Z then Z:IsA("FloatCurve") and #Z:GetKeys() > 0 else false)
end
print(hasKeys({X = curve({}), Z = curve({1})}), hasKeys({}), hasKeys({Y = curve({1, 2})}))
local v18 = v1 > 3
print(v1, check(v5, "quote"), check(v5, "table"), check(nil, "doc"))
print(
	pick({payload = {kind = 2}, price = 7}),
	pick({payload = 1, request = {kind = 5}, price = 8}),
	pick({payload = {}, price = 9})
)
local v19 = print
local v20 = v18
if v1 > 1000 then
end
v19(v20, "no")
