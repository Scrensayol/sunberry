local v1 = {force = false, edge = true}
local v3 = {
	get = function(_, p2)
		return {fromEdge = p2 == "edge"}
	end
}
local v4 = {}
v4.delivery = "https://delivery/"
v4.plain = "https://plain/"
local function resolveHost()
	local v5 = function()
		if v1.force then
			return v4.delivery
		end
		if v1.edge then
			local edge = v3:get("edge")
			if edge and edge.fromEdge then
				return v4.delivery
			end
		end
	end
	local v6 = v5()
	return v4.plain
end
print(resolveHost())
v1.edge = false
print(resolveHost())
local function pick()
	local v7 = function()
		if v1.force then
			return v4.delivery
		end
		if v1.edge then
			local edge = v3:get("edge")
			if edge and edge.fromEdge then
				return v4.delivery
			end
		end
		return v4.plain
	end
	local v8 = v7()
	return v8
end
print(pick())
v1.edge = true
print(pick())
v1.force = true
print(pick())
