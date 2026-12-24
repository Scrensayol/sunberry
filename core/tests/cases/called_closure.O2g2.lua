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
local v2 = print
if flags.force then
	local delivery = urls.delivery
else
	local v3
	local edge = flags.edge
	if edge then
		v3 = layers:get("edge")
		edge = v3
	end
	local v4 = not edge
	if not v4 then
		local v5 = not v3.fromEdge
		if not v5 then
			local delivery2 = urls.delivery
			v5 = false
		end
		v4 = v5
	end
end
v2(urls.plain)
flags.edge = false
local v6 = print
if flags.force then
	local delivery3 = urls.delivery
else
	local v7
	local edge2 = flags.edge
	if edge2 then
		v7 = layers:get("edge")
		edge2 = v7
	end
	local v8 = not edge2
	if not v8 then
		local v9 = not v7.fromEdge
		if not v9 then
			local delivery4 = urls.delivery
			v9 = false
		end
		v8 = v9
	end
end
v6(urls.plain)
local function pick()
	local v10 = function()
		if flags.force then
			return urls.delivery
		end
		if flags.edge then
			local data2 = layers:get("edge")
			if data2 and data2.fromEdge then
				return urls.delivery
			end
		end
		return urls.plain
	end
	local host = v10()
	return host
end
local v11 = print
local v12
if flags.force then
	v12 = urls.delivery
else
	local v13
	local edge3 = flags.edge
	if edge3 then
		v13 = layers:get("edge")
		edge3 = v13
	end
	local v14 = not edge3
	if not v14 then
		local v15 = not v13.fromEdge
		if not v15 then
			v12 = urls.delivery
			v15 = false
		end
		v14 = v15
	end
	if v14 then
		v12 = urls.plain
	end
end
v11(v12)
flags.edge = true
local v16 = print
local v17
if flags.force then
	v17 = urls.delivery
else
	local v18
	local edge4 = flags.edge
	if edge4 then
		v18 = layers:get("edge")
		edge4 = v18
	end
	local v19 = not edge4
	if not v19 then
		local v20 = not v18.fromEdge
		if not v20 then
			v17 = urls.delivery
			v20 = false
		end
		v19 = v20
	end
	if v19 then
		v17 = urls.plain
	end
end
v16(v17)
flags.force = true
local v21 = print
local v22
if flags.force then
	v22 = urls.delivery
else
	local v23
	local edge5 = flags.edge
	if edge5 then
		v23 = layers:get("edge")
		edge5 = v23
	end
	local v24 = not edge5
	if not v24 then
		local v25 = not v23.fromEdge
		if not v25 then
			v22 = urls.delivery
			v25 = false
		end
		v24 = v25
	end
	if v24 then
		v22 = urls.plain
	end
end
v21(v22)
