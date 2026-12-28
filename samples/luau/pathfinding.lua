local v1 = {
	"S....#....",
	".##..#.##.",
	".#...#..#.",
	".#.###..#.",
	"...#....#G",
	"##.#.####.",
	".........."
}
local function parse(p2)
	local v3, v4, v5 = {}, nil, nil
	for i, v in ipairs(p2) do
		v3[i] = {}
		for i2 = 1, #v do
			local v6 = v:sub(i2, i2)
			v3[i][i2] = v6 ~= "#"
			if v6 == "S" then
				v4 = {x = i2, y = i}
			elseif v6 == "G" then
				v5 = {x = i2, y = i}
			end
		end
	end
	return v3, v4, v5
end
local function key(p7, p8)
	return p8 * 1000 + p7
end
local function heuristic(p9, p10)
	return math.abs(p9.x - p10.x) + math.abs(p9.y - p10.y)
end
local v11 = {}
v11.__index = v11
function v11.new()
	return setmetatable({items = {}, size = 0}, v11)
end
function v11:push(node, priority)
	self.size += 1
	local size = self.size
	self.items[size] = {node = node, priority = priority}
	while size > 1 do
		local v12 = size // 2
		if self.items[v12].priority <= self.items[size].priority then
			break
		end
		local items, items2, v13 = self.items, self.items, self.items[size]
		local v14 = self.items[v12]
		items[v12] = v13
		items2[size] = v14
		size = v12
	end
end
function v11:pop()
	if self.size == 0 then
		return nil
	end
	local v15 = self.items[1]
	self.items[1] = self.items[self.size]
	self.items[self.size] = nil
	self.size -= 1
	local v16 = 1
	while true do
		local v17, v18, v19 = v16, v16 * 2, v16 * 2 + 1
		if v18 <= self.size and self.items[v18].priority < self.items[v17].priority then
			v17 = v18
		end
		if v19 <= self.size and self.items[v19].priority < self.items[v17].priority then
			v17 = v19
		end
		if v17 == v16 then
			break
		end
		local items, items2, v20 = self.items, self.items, self.items[v16]
		local v21 = self.items[v17]
		items[v17] = v20
		items2[v16] = v21
		v16 = v17
	end
	return v15.node
end
local v22 = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
local function findPath(p23, p24, p25)
	local v26 = v11.new()
	local v27 = {}
	local v28 = {[key(p24.x, p24.y)] = 0}
	v26:push(p24, heuristic(p24, p25))
	local v29 = 0
	while v26.size > 0 do
		local v30 = v26:pop()
		v29 += 1
		if v30.x == p25.x and v30.y == p25.y then
			local v31 = {v30}
			local v32 = key(v30.x, v30.y)
			while v27[v32] do
				v30 = v27[v32]
				table.insert(v31, 1, v30)
				v32 = key(v30.x, v30.y)
			end
			return v31, v29
		end
		for _, v in v22 do
			local v33, v34 = v30.x + v[1], v30.y + v[2]
			if p23[v34] and p23[v34][v33] then
				local v35 = key(v33, v34)
				local v36 = v28[key(v30.x, v30.y)] + 1
				if v28[v35] == nil or v36 < v28[v35] then
					v28[v35] = v36
					v27[v35] = v30
					local v37 = {x = v33, y = v34}
					v26:push(v37, v36 + heuristic(v37, p25))
				end
			end
		end
	end
	return nil, v29
end
local v38, v39, v40 = parse(v1)
local v41, v42 = findPath(v38, v39, v40)
if v41 then
	local v43 = {}
	for k, v in v41 do
		v43[k] = `({v.x},{v.y})`
	end
	print(`found a path of {#v41 - 1} steps after visiting {v42} cells`)
	print(table.concat(v43, " "))
else
	print("no path")
end
