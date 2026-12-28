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
	if p6 ~= nil and isInside(p6, p7) then
		return "inside " .. p7
	end
	return "outside " .. p7
end
local v8 = {Asset = 1, Bundle = 2, Look = 3}
local v9 = {GamePass = 4, Product = 5}
local function isSupported(payload, p10)
	if type(payload) == "table" then
		local kind = payload.kind
		if kind == 1 or kind == 2 or kind == 3 then
			return true
		end
	end
	if p10 ~= 4 and p10 ~= 5 then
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
local function scan(p11, p12)
	if #p11 > 0 then
		local v13 = 0
		repeat
			v13 += 1
			if p11[v13] == p12 then
				v1 += 100
				return
			end
		until #p11 <= v13
		return
	end
	if p12 then
		v1 += 1
	end
end
local v14 = {1, 2, 3}
if #v14 > 0 then
	local v15 = 0
	repeat
		v15 += 1
		if v14[v15] == 2 then
			v1 += 100
			break
		end
	until #v14 <= v15
else
	v1 += 1
end
local v16 = {}
if #v16 > 0 then
	local v17 = 0
	repeat
		v17 += 1
		if v16[v17] == true then
			v1 += 100
			break
		end
	until #v16 <= v17
else
	v1 += 1
end
local function curve(p18)
	return {
		IsA = function(_, p19)
			return p19 == "FloatCurve"
		end,
		GetKeys = function()
			return p18
		end
	}
end
local function hasKeys(p20)
	local X = p20.X
	local Y = p20.Y
	local Z = p20.Z
	return (if not X then false else X:IsA("FloatCurve") and #X:GetKeys() > 0)
		or (if not Y then false else Y:IsA("FloatCurve") and #Y:GetKeys() > 0)
		or (if Z then Z:IsA("FloatCurve") and #Z:GetKeys() > 0 else false)
end
print(hasKeys({X = curve({}), Z = curve({1})}), hasKeys({}), hasKeys({Y = curve({1, 2})}))
local v21 = v1 > 3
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
local v22 = print
local v23 = v21
if v1 > 1000 then
end
v22(v23, "no")
