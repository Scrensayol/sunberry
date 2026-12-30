local function a(v, w)
	local x = v:Get(w)
	print(x)
	if not v.fine then
		x = 0
	end
	if w then
		w = nil
		x = print(1)
	end
end
M.a = a
local function one_line(v, w)
	local x = v:Get(w)
	print(x)
	if not v.fine then
		x = 0
	end
end
local function keeps_new_local(v, c)
	local vector3 = v:Get(1)
	print(vector3)
	local x
	if c then
		x = 1
	end
	print(x)
end
M.one_line = one_line
M.keeps_new_local = keeps_new_local
