local v1 = {force = false, edge = true}
local v2 = {
	get = function(_, key)
		return {fromEdge = key == "edge"}
	end
}
local v3 = {}
v3.delivery = "https://delivery/"
v3.plain = "https://plain/"
local function resolveHost()
	local v4 = function()
		if v1.force then
			return v3.delivery
		end
		if v1.edge then
			local edge = v2:get("edge")
			if edge and edge.fromEdge then
				return v3.delivery
			end
		end
	end
	local v5 = v4()
	return v3.plain
end
print(resolveHost())
v1.edge = false
print(resolveHost())
local function pick()
	local v6 = function()
		if v1.force then
			return v3.delivery
		end
		if v1.edge then
			local edge = v2:get("edge")
			if edge and edge.fromEdge then
				return v3.delivery
			end
		end
		return v3.plain
	end
	local v7 = v6()
	return v7
end
print(pick())
v1.edge = true
print(pick())
v1.force = true
print(pick())
