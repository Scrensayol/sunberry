local flags = {force = false, edge = true}
local layers = {
	get = function(_, key)
		return {fromEdge = key == "edge"}
	end
}
local urls = {}
urls.delivery = "https://delivery/"
urls.plain = "https://plain/"
local function resolveHost()
	local v1 = function()
		if flags.force then
			return urls.delivery
		end
		if flags.edge then
			local data = layers:get("edge")
			if data and data.fromEdge then
				return urls.delivery
			end
		end
	end
	local _ = v1()
	return urls.plain
end
local print2 = print
if flags.force then
	local delivery = urls.delivery
else
	local edge
	local edge2 = flags.edge
	if edge2 then
		edge = layers:get("edge")
		edge2 = edge
	end
	local notEdge = not edge2
	if not notEdge then
		local notFromEdge = not edge.fromEdge
		if not notFromEdge then
			local delivery = urls.delivery
			notFromEdge = false
		end
		notEdge = notFromEdge
	end
end
print2(urls.plain)
flags.edge = false
local print3 = print
if flags.force then
	local delivery = urls.delivery
else
	local edge
	local edge2 = flags.edge
	if edge2 then
		edge = layers:get("edge")
		edge2 = edge
	end
	local notEdge = not edge2
	if not notEdge then
		local notFromEdge = not edge.fromEdge
		if not notFromEdge then
			local delivery = urls.delivery
			notFromEdge = false
		end
		notEdge = notFromEdge
	end
end
print3(urls.plain)
local function pick()
	local v2 = function()
		if flags.force then
			return urls.delivery
		end
		if flags.edge then
			local data = layers:get("edge")
			if data and data.fromEdge then
				return urls.delivery
			end
		end
		return urls.plain
	end
	local host = v2()
	return host
end
local print4 = print
local delivery
if flags.force then
	delivery = urls.delivery
else
	local edge
	local edge2 = flags.edge
	if edge2 then
		edge = layers:get("edge")
		edge2 = edge
	end
	local notEdge = not edge2
	if not notEdge then
		local notFromEdge = not edge.fromEdge
		if not notFromEdge then
			delivery = urls.delivery
			notFromEdge = false
		end
		notEdge = notFromEdge
	end
	if notEdge then
		delivery = urls.plain
	end
end
print4(delivery)
flags.edge = true
local print5 = print
if flags.force then
	delivery = urls.delivery
else
	local edge
	local edge2 = flags.edge
	if edge2 then
		edge = layers:get("edge")
		edge2 = edge
	end
	local notEdge = not edge2
	if not notEdge then
		local notFromEdge = not edge.fromEdge
		if not notFromEdge then
			delivery = urls.delivery
			notFromEdge = false
		end
		notEdge = notFromEdge
	end
	if notEdge then
		delivery = urls.plain
	end
end
print5(delivery)
flags.force = true
local print6 = print
if flags.force then
	delivery = urls.delivery
else
	local edge
	local edge2 = flags.edge
	if edge2 then
		edge = layers:get("edge")
		edge2 = edge
	end
	local notEdge = not edge2
	if not notEdge then
		local notFromEdge = not edge.fromEdge
		if not notFromEdge then
			delivery = urls.delivery
			notFromEdge = false
		end
		notEdge = notFromEdge
	end
	if notEdge then
		delivery = urls.plain
	end
end
print6(delivery)
