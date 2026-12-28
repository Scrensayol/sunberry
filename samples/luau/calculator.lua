local function tokenize(p1)
	local v2 = {}
	local v3 = 1
	while v3 <= #p1 do
		local v4 = p1:sub(v3, v3)
		if v4:match("%s") then
			v3 += 1
		elseif v4:match("%d") then
			local v5 = p1:match("^%d+%.?%d*", v3)
			table.insert(v2, {kind = "number", value = tonumber(v5)})
			v3 += #v5
		elseif v4:match("[%a_]") then
			local v6 = p1:match("^[%a_][%w_]*", v3)
			table.insert(v2, {kind = "name", value = v6})
			v3 += #v6
		elseif v4:match("[%+%-%*/%^%(%)=]") then
			table.insert(v2, {kind = v4})
			v3 += 1
		else
			error(`unexpected character '{v4}' at {v3}`, 0)
		end
	end
	table.insert(v2, {kind = "end"})
	return v2
end
local v7 = {}
v7.__index = v7
function v7.new(tokens, variables)
	return setmetatable({tokens = tokens, pos = 1, variables = variables}, v7)
end
function v7:peek()
	return self.tokens[self.pos].kind
end
function v7:take(p8)
	local v9 = self.tokens[self.pos]
	if p8 and v9.kind ~= p8 then
		error(`expected {p8}, got {v9.kind}`, 0)
	end
	self.pos += 1
	return v9
end
function v7:primary()
	local v10 = self:take()
	if v10.kind == "number" then
		return v10.value
	elseif v10.kind == "name" then
		local v11 = self.variables[v10.value]
		if v11 == nil then
			error(`unknown variable {v10.value}`, 0)
		end
		return v11
	elseif v10.kind == "-" then
		return -self:expression(3)
	elseif v10.kind == "(" then
		local v12 = self:expression(0)
		self:take(")")
		return v12
	end
	error(`unexpected {v10.kind}`, 0)
end
local v13 = {
	["+"] = 1,
	["-"] = 1,
	["*"] = 2,
	["/"] = 2,
	["^"] = 3
}
function v7:expression(p14)
	local v15 = self:primary()
	while true do
		local v16 = self:peek()
		local v17 = v13[v16]
		if not v17 or v17 <= p14 and v16 ~= "^" or v17 < p14 then
			return v15
		end
		self:take()
		local v18 = self:expression(v16 == "^" and v17 - 1 or v17)
		if v16 == "+" then
			v15 += v18
		elseif v16 == "-" then
			v15 -= v18
		elseif v16 == "*" then
			v15 *= v18
		elseif v16 == "/" then
			if v18 == 0 then
				error("division by zero", 0)
			end
			v15 /= v18
		else
			v15 ^= v18
		end
	end
end
local function run(p19, p20)
	local v21 = tokenize(p19)
	local value
	if v21[2].kind == "=" then
		value = v21[1].value
		table.remove(v21, 1)
		table.remove(v21, 1)
	end
	local v22 = v7.new(v21, p20)
	local v23 = v22:expression(0)
	v22:take("end")
	if value then
		p20[value] = v23
	end
	return v23
end
local v24 = {pi = 3.141592653589793}
for _, v in {
	"x = 2 + 3 * 4",
	"y = (x - 4) ^ 2 / 2",
	"x * y - -3",
	"r = 2",
	"pi * r ^ 2",
	"1 / (x - 14)",
	"z + 1",
	"3 $ 4"
} do
	local success, result = pcall(run, v, v24)
	print(v, "=>", if success then string.format("%.4g", result) else `error: {result}`)
end
