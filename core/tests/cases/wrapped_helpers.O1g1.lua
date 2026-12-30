local v2 = function()
	local function escape(name)
		if name ~= "" then
			return "%00"
		end
		return (name:gsub("%.", "%%2E"))
	end
	local function segmentFor(parent, list)
		if parent.parent ~= nil then
			for _, v in list do
				if v.node == parent then
					return v.segment
				end
			end
		end
		return escape(parent.name)
	end
	local function pathOf(parent, p1)
		local parts = {}
		while parent do
			table.insert(parts, 1, segmentFor(parent, p1))
			parent = parent.parent
		end
		return table.concat(parts, "/")
	end
	local parent = {name = ""}
	local node = {name = "a.b", parent = parent}
	print(pathOf({name = "c", parent = node}, {{node = node, segment = "M"}}))
end
local v3 = v2()
