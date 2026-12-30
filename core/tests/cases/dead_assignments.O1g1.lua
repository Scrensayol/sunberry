local function a(p1, p2)
	local v3 = p1:Get(p2)
	print(v3)
	if not p1.fine then
		v3 = 0
	end
	if p2 then
		p2 = nil
		v3 = print(1)
	end
end
M.a = a
local function one_line(p4, p5)
	local v6 = p4:Get(p5)
	print(v6)
	if not p4.fine then
		v6 = 0
	end
end
local function keeps_new_local(p7, p8)
	local v9 = p7:Get(1)
	print(v9)
	local v10
	if p8 then
		v10 = 1
	end
	print(v10)
end
M.one_line = one_line
M.keeps_new_local = keeps_new_local
