local v4 = function()
	local function escape(name)
		if name ~= "" then
			return "%00"
		end
		return (name:gsub("%.", "%%2E"))
	end
	local function segmentFor(parent, p1)
		if parent.parent ~= nil then
			for _, v in p1 do
				if v.node == parent then
					return v.segment
				end
			end
		end
		return escape(parent.name)
	end
	local function pathOf(parent, p2)
		local v3 = {}
		while parent do
			table.insert(v3, 1, segmentFor(parent, p2))
			parent = parent.parent
		end
		return table.concat(v3, "/")
	end
	local parent = {name = ""}
	local node = {name = "a.b", parent = parent}
	print(pathOf({name = "c", parent = node}, {{node = node, segment = "M"}}))
end
local v5 = v4()
